import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter/foundation.dart';

const String nothingToStopProblem = 'Agon is not working now';

abstract interface class AgonRepository implements Listenable {
  AgonChat? get chat;

  Future<ChatMessage?> sendMessage(
    String text, {
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  });

  Future<void> refreshChat();

  Future<void> stop();

  void leaveChat();

  Future<AttachedFile> attachFile(String path);

  Future<Uint8List> readPicture(AttachedFile file);

  Future<void> openWorkspace(WorkspaceId workspaceId);

  Future<Object?> lookUp(AgonAction action);
}
