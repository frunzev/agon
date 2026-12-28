import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/agon/listenable_waiting.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';

Future<String?> waitForTaskAnswer({
  required RunId runId,
  required int earlierAnswerCount,
  required TaskRepository taskRepository,
  required ValueGetter<bool> isUnwanted,
}) async {
  taskRepository.watchRun(runId);
  try {
    await waitUntil(
      taskRepository,
      () =>
          isUnwanted() ||
          _hasEnded(_findTaskChat(runId, taskRepository), earlierAnswerCount),
    );
  } finally {
    taskRepository.stopWatchingRun(runId);
  }

  final AgonChat? taskChat = _findTaskChat(runId, taskRepository);
  if (taskChat == null || taskChat.turn != AgonTurn.answered) {
    return null;
  }
  return taskChat.answers.last;
}

bool _hasEnded(AgonChat? taskChat, int earlierAnswerCount) {
  if (taskChat == null) {
    return true;
  }
  return switch (taskChat.turn) {
    AgonTurn.working => false,
    AgonTurn.stopped => true,
    AgonTurn.answered => taskChat.answers.length > earlierAnswerCount,
  };
}

AgonChat? _findTaskChat(RunId runId, TaskRepository taskRepository) {
  try {
    return readTaskChat(taskRepository.findRun(runId));
  } on RecordNotFound {
    return null;
  }
}
