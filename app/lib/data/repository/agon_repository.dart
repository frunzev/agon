import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agon_action.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/runner.dart';

const String nothingToStopProblem = 'Agon is not working now';

abstract interface class AgonRepository implements Listenable {
  AgonChat? get chat;

  Future<void> sendMessage(
    String text, {
    AgentChoice? choice,
    RunnerTarget? runnerOfNewChat,
  });

  Future<void> stop();

  void leaveChat();

  Future<Object?> lookUp(AgonAction action);
}
