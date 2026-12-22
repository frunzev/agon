import 'dart:math';

import 'runner_repository_rig.dart';

String addRunnerToCurrentWorkspace(Random random, RunnerRig rig) {
  return rig.node.addRunnerIn(random, rig.workspaces.currentWorkspace().id);
}

Future<RunnerRig> loadRunnerRigWithCurrentRunner(Random random) async {
  final RunnerRig rig = buildRunnerRig(random);
  addRunnerToCurrentWorkspace(random, rig);
  await rig.repository.load();
  return rig;
}
