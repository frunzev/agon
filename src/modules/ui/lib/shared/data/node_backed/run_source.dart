import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter/foundation.dart';

abstract interface class RunSource implements Listenable {
  Run findRun(RunId runId);

  Task findTask(TaskId taskId);

  Future<Run> refreshRun(RunId runId);
}
