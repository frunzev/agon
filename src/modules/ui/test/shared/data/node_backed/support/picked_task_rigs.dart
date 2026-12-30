import 'dart:math';

import 'package:agent_orchestration/shared/data/models/task.dart';

import '../../../../support/random_inputs.dart';
import 'task_repository_rig.dart';

typedef RigWithPickedTask = ({TaskRepositoryRig rig, Task task});

Future<RigWithPickedTask?> openRigWithRandomTask(Random random) async {
  final TaskRepositoryRig rig = await openSeededTaskRepositoryRig(random);
  final List<Task> listed = rig.tasks.listTasks();
  if (listed.isEmpty) {
    closeTaskRepositoryRig(rig);
    return null;
  }
  return (rig: rig, task: pickOne(random, listed));
}
