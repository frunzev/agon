import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/bridge/codecs/change_values.dart' as node;
import 'package:agent_orchestration/bridge/commands/agon_commands.dart';
import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/agon_repository.dart';
import 'package:agent_orchestration/data/repository/chat_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';

final class NodeBackedAgonRepository extends ChangeNotifier
    implements AgonRepository, NodeSynchronized {
  NodeBackedAgonRepository({
    required NodeCommandChannel channel,
    required TaskRepository taskRepository,
    required ChatRepository chatRepository,
    required WorkspaceRepository workspaceRepository,
  }) : _channel = channel,
       _taskRepository = taskRepository,
       _chatRepository = chatRepository,
       _workspaceRepository = workspaceRepository {
    _taskRepository.addListener(notifyListeners);
    _workspaceRepository.addListener(_loadAfterWorkspaceChange);
  }

  final NodeCommandChannel _channel;
  final TaskRepository _taskRepository;
  final ChatRepository _chatRepository;
  final WorkspaceRepository _workspaceRepository;
  AgonChatView? _found;
  RunId? _leftRunId;

  @override
  AgonChat? get chat {
    final AgonChatView? found = _found;
    if (found == null || found.runId == _leftRunId) {
      return null;
    }

    final Run run = _taskRepository.findRun(found.runId);
    final ChatMessage firstMessage = ChatMessage(
      at: run.startedAt,
      author: ChatAuthor.you,
      text: found.firstMessage,
      isError: false,
      waitingToSend: false,
    );
    return AgonChat(
      messages: <ChatMessage>[firstMessage, ...run.chat],
      turn: findAgonTurn(status: run.status, messages: run.chat),
    );
  }

  @override
  Future<void> sendMessage(String text) async {
    final AgonChatView? found = _found;
    if (found != null && found.runId != _leftRunId) {
      await _chatRepository.sendMessage(found.runId, text);
      return;
    }

    final AgonChatView? started = await executeNodeCommand(
      _channel,
      StartAgonChatCommand(
        workspaceId: _workspaceRepository.currentWorkspace().id,
        message: text,
      ),
    );
    await _show(started);
  }

  @override
  void leaveChat() {
    _leftRunId = _found?.runId;
    notifyListeners();
  }

  @override
  Future<Object?> lookUp(AgonAction action) {
    return executeNodeCommand(_channel, LookUpForAgonCommand(action));
  }

  @override
  Future<void> load() async {
    final WorkspaceId? workspaceId = findCurrentWorkspaceId(
      _workspaceRepository,
    );
    if (workspaceId == null) {
      return;
    }

    final AgonChatView? found = await executeNodeCommand(
      _channel,
      FindAgonChatCommand(workspaceId: workspaceId),
    );
    if (findCurrentWorkspaceId(_workspaceRepository) == workspaceId) {
      await _show(found);
    }
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    if (topic case node.AreaChanged(area: node.ChangeArea.tasks)) {
      await load();
    }
  }

  @override
  void dispose() {
    _taskRepository.removeListener(notifyListeners);
    _workspaceRepository.removeListener(_loadAfterWorkspaceChange);
    super.dispose();
  }

  void _loadAfterWorkspaceChange() {
    startBackgroundNodeWork(load);
  }

  Future<void> _show(AgonChatView? found) async {
    final RunId? shownRunId = _found?.runId;
    final RunId? foundRunId = found?.runId;
    if (foundRunId != null) {
      await _taskRepository.refreshRun(foundRunId);
    }

    if (foundRunId != shownRunId) {
      if (shownRunId != null) {
        _taskRepository.stopWatchingRun(shownRunId);
      }
      if (foundRunId != null) {
        _taskRepository.watchRun(foundRunId);
      }
    }
    _found = found;
    notifyListeners();
  }
}
