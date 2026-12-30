import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/agon_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/attached_file_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/run_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/attached_picture_reading.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/turn_choice.dart';
import 'package:agent_orchestration/shared/data/server_waiting.dart';
import 'package:flutter/foundation.dart';

final class NodeBackedAgonRepository extends ChangeNotifier
    implements AgonRepository, NodeSynchronized {
  NodeBackedAgonRepository({
    required NodeCommandChannel channel,
    required TaskRepository taskRepository,
    required WorkspaceRepository workspaceRepository,
    required List<NodeSynchronized> workspaceContents,
  }) : _channel = channel,
       _taskRepository = taskRepository,
       _workspaceRepository = workspaceRepository,
       _workspaceContents = workspaceContents {
    _taskRepository.addListener(notifyListeners);
    _workspaceRepository.addListener(_loadAfterWorkspaceChange);
  }

  final NodeCommandChannel _channel;
  final TaskRepository _taskRepository;
  final WorkspaceRepository _workspaceRepository;
  final List<NodeSynchronized> _workspaceContents;
  final FetchSequence _fetches = FetchSequence();
  AgonChatView? _found;
  RunId? _leftRunId;
  bool _isDisposed = false;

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
      choice: findTurnChoice(stepChoice: found.choice, messages: run.chat),
      runsOn: found.runsOn,
      problem: run.failure?.reason,
    );
  }

  @override
  Future<ChatMessage?> sendMessage(
    String text, {
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  }) async {
    final AgonChatView? found = _found;
    final AgonChat? openChat = chat;
    if (found != null && openChat != null) {
      final ChatMessage sent = await executeNodeCommand(
        _channel,
        SendChatMessageCommand(
          workspaceId: found.workspaceId,
          runId: found.runId,
          text: text,
          choice: choice == openChat.choice ? null : choice,
        ),
      );
      await runLoggingNodeFailures(
        () => _taskRepository.refreshRun(found.runId),
      );
      return sent;
    }

    final int change = _fetches.startLocalChange();
    final AgonChatView? started = await executeNodeCommand(
      _channel,
      StartAgonChatCommand(
        workspaceId: _workspaceRepository.currentWorkspace().id,
        message: text,
        choice: choice,
        runsOn: runnerOfNewChat,
      ),
    );
    await askUntilServerAnswers(
      () => _readRunOf(started),
      isUnwanted: () => _isDisposed,
    );
    if (_isDisposed) {
      return null;
    }

    _fetches.finishLocalChange(change, reloadWhenOvertaken: load);
    _show(started);
    return chat?.messages.first;
  }

  @override
  Future<void> refreshChat() => _readRunOf(_found);

  @override
  Future<void> stop() async {
    final AgonChatView? found = _found;
    if (found == null || chat == null) {
      throw PeopleFacingRefusal(nothingToStopProblem);
    }
    await _taskRepository.cancelRun(found.runId);
  }

  @override
  void leaveChat() {
    _leftRunId = _found?.runId;
    notifyListeners();
  }

  @override
  Future<AttachedFile> attachFile(String path) {
    return executeNodeCommand(
      _channel,
      AttachFileCommand(workspaceId: _findChatWorkspaceId(), path: path),
    );
  }

  @override
  Future<Uint8List> readPicture(AttachedFile file) {
    return readAttachedPicture(
      _channel,
      workspaceId: _findChatWorkspaceId(),
      file: file,
    );
  }

  @override
  Future<void> openWorkspace(WorkspaceId workspaceId) async {
    await _workspaceRepository.switchWorkspace(workspaceId);
    for (final NodeSynchronized contents in _workspaceContents) {
      await contents.load();
    }
  }

  @override
  Future<Object?> lookUp(AgonAction action) {
    return executeNodeCommand(_channel, LookUpForAgonCommand(action));
  }

  @override
  Future<void> load() async {
    if (findCurrentWorkspaceId(_workspaceRepository) == null) {
      return;
    }

    final int fetch = _fetches.startFetch();
    final AgonChatView? found = await executeNodeCommand(
      _channel,
      const FindAgonChatCommand(),
    );
    await _readRunOf(found);
    if (_fetches.acceptIfNewest(fetch)) {
      _show(found);
    } else if (_fetches.isLatestFetch(fetch)) {
      await load();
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
    _isDisposed = true;
    _taskRepository.removeListener(notifyListeners);
    _workspaceRepository.removeListener(_loadAfterWorkspaceChange);
    super.dispose();
  }

  void _loadAfterWorkspaceChange() {
    startBackgroundNodeWork(load);
  }

  WorkspaceId _findChatWorkspaceId() {
    final AgonChatView? openChat = chat == null ? null : _found;
    return openChat?.workspaceId ?? _workspaceRepository.currentWorkspace().id;
  }

  Future<void> _readRunOf(AgonChatView? found) async {
    if (found != null) {
      await _taskRepository.refreshRun(found.runId);
    }
  }

  void _show(AgonChatView? found) {
    final RunId? foundRunId = found?.runId;
    final RunId? shownRunId = _found?.runId;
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
