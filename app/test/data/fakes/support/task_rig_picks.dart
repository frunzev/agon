import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';

import '../../../support/random_inputs.dart';
import 'startable_drafts.dart';
import 'task_inputs.dart';
import 'task_rigs.dart';

typedef StartableTaskPick = ({TaskRig rig, Task task});

typedef RunPick = ({TaskRig rig, Run run});

typedef SeededTaskPick = ({
  TaskSeed seed,
  FakeTaskRepository repository,
  Task task,
});

List<StartableTaskPick> pickStartableTasks(Random random) {
  final List<StartableTaskPick> picks = <StartableTaskPick>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    final TaskRig rig = buildTaskRig(randomTaskSeed(random));
    final List<Task> startable = listStartableTasks(rig);
    if (startable.isEmpty) {
      continue;
    }
    picks.add((rig: rig, task: pickOne(random, startable)));
  }
  return picks;
}

List<RunPick> pickRunsWithStatus(Random random, Set<RunStatus> statuses) {
  final List<RunPick> picks = <RunPick>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    final TaskRig rig = buildTaskRig(randomTaskSeed(random));
    final List<Run> matching = listRunsWithStatus(rig.repository, statuses);
    if (matching.isEmpty) {
      continue;
    }
    picks.add((rig: rig, run: pickOne(random, matching)));
  }
  return picks;
}

List<SeededTaskPick> pickSeededTasks(Random random) {
  final List<SeededTaskPick> picks = <SeededTaskPick>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    final TaskSeed seed = randomTaskSeed(random);
    if (seed.tasks.isEmpty) {
      continue;
    }
    final FakeTaskRepository repository = buildSeededTaskRepository(seed);
    final Task task = pickOne(random, seed.tasks);
    picks.add((seed: seed, repository: repository, task: task));
  }
  return picks;
}

Future<StartableTaskPick> createRandomStartableTask(Random random) async {
  final TaskRig rig = buildTaskRig(randomTaskSeed(random));
  final TaskDraft draft = randomStartableTaskDraft(random, rig.flows);
  final Task task = await rig.repository.createTask(draft);
  return (rig: rig, task: task);
}
