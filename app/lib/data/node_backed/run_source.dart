import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';

abstract interface class RunSource implements Listenable {
  Run findRun(RunId runId);

  Task findTask(TaskId taskId);

  Future<Run> refreshRun(RunId runId);
}
