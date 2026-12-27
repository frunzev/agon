import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/attached_file.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';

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
