import 'package:agent_orchestration/shared/bridge/codecs/run_chat_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/attached_file_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/run_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/attached_picture_reading.dart';
import 'package:agent_orchestration/shared/data/repository/chat_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/rules/run_conversation.dart';
import 'package:agent_orchestration/shared/data/rules/unicode_white_space.dart';
import 'package:flutter/foundation.dart';

const String _emptyMessageProblem = 'Write a message first';

final class NodeBackedChatRepository implements ChatRepository {
  const NodeBackedChatRepository({
    required NodeCommandChannel channel,
    required RunSource runSource,
    required ProjectRepository projectRepository,
  }) : _channel = channel,
       _runSource = runSource,
       _projectRepository = projectRepository;

  final NodeCommandChannel _channel;
  final RunSource _runSource;
  final ProjectRepository _projectRepository;

  @override
  void addListener(VoidCallback listener) {
    _runSource.addListener(listener);
  }

  @override
  void removeListener(VoidCallback listener) {
    _runSource.removeListener(listener);
  }

  @override
  Conversation findConversation(RunId runId) {
    return buildConversationFromRun(_runSource.findRun(runId));
  }

  @override
  Future<ChatMessage> sendMessage(
    RunId runId,
    String text, {
    AgentChoice? choice,
    String? forStep,
  }) async {
    final String trimmedText = trimUnicodeWhiteSpace(text);
    if (trimmedText.isEmpty) {
      throw PeopleFacingRefusal(_emptyMessageProblem);
    }

    final node.ChatMessage sent = await executeNodeCommand(
      _channel,
      SendChatMessageCommand(
        workspaceId: _findRunWorkspaceId(runId),
        runId: runId,
        text: trimmedText,
        choice: choice,
        forStep: forStep,
      ),
    );
    await runLoggingNodeFailures(() => _runSource.refreshRun(runId));
    return sent;
  }

  @override
  Future<AttachedFile> attachFile(RunId runId, String path) {
    return executeNodeCommand(
      _channel,
      AttachFileCommand(workspaceId: _findRunWorkspaceId(runId), path: path),
    );
  }

  @override
  Future<Uint8List> readPicture(RunId runId, AttachedFile file) {
    return readAttachedPicture(
      _channel,
      workspaceId: _findRunWorkspaceId(runId),
      file: file,
    );
  }

  WorkspaceId _findRunWorkspaceId(RunId runId) {
    final Run run = _runSource.findRun(runId);
    final Task task = _runSource.findTask(run.taskId);
    final Project project = _projectRepository.findProject(task.projectId);
    return project.workspaceId;
  }
}
