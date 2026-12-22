import 'dart:math';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';

import '../../../support/random_inputs.dart';
import 'task_inputs.dart';
import 'task_rigs.dart';

typedef RetryableRun = ({TaskRig rig, Run stopped});

List<Run> listRetryableRuns(TaskRig rig) {
  return <Run>[
    for (final Run run in listRunsWithStatus(
      rig.repository,
      stoppedRunStatuses,
    ))
      if (!rig.repository.listRuns(run.taskId).any(isRunActive) &&
          rig.repository.listRuns(run.taskId).first.id == run.id)
        run,
  ];
}

RetryableRun? pickRetryableRunOnRandomRig(Random random) {
  final TaskRig rig = buildTaskRig(randomTaskSeed(random));
  final List<Run> retryable = listRetryableRuns(rig);
  if (retryable.isEmpty) {
    return null;
  }
  return (rig: rig, stopped: pickOne(random, retryable));
}
