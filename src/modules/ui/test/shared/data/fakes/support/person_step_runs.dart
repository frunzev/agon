import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

import '../../../../support/fakes.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/workflow_repositories.dart';
import '../../node_backed/support/node_backed_harness.dart';
import 'task_inputs.dart';

const String _runningStatus = 'running';

Task _buildAskingTask(Random random, TaskId taskId) {
  return Task.fromDraft(
    id: taskId,
    draft: randomTaskDraft(random),
    schedule: null,
    status: TaskStatus.running,
    createdAt: randomUtcMoment(random),
  );
}

FakeTaskRepository buildRunsAskingSteps(
  Random random,
  List<OpenPersonStep> openSteps,
) {
  final Map<TaskId, Task> tasks = <TaskId, Task>{};
  final Map<RunId, Run> runs = <RunId, Run>{};
  for (final OpenPersonStep openStep in openSteps) {
    final TaskId taskId = TaskId('task-of-${openStep.runId.value}');
    tasks[taskId] ??= _buildAskingTask(random, taskId);
    runs[openStep.runId] ??= buildSeededRun(
      random,
      runId: openStep.runId.value,
      taskId: taskId,
      number: runs.length + 1,
      status: _runningStatus,
    );
  }

  return buildTaskRepository(
    tasks: tasks.values.toList(),
    runs: runs.values.toList(),
    workflows: buildGalleryWorkflowRepository(),
  );
}
