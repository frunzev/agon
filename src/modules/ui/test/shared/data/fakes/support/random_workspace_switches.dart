import 'dart:math';

import '../../../../support/random_inputs.dart';
import 'workspace_work_rig.dart';

const int _largestSwitchCount = 4;

Future<int> switchWorkspaceRandomTimes(
  Random random,
  WorkspaceWorkRig rig,
) async {
  final int switches = 1 + random.nextInt(_largestSwitchCount);
  for (int step = 0; step < switches; step += 1) {
    await rig.workspaces.switchWorkspace(pickOne(random, rig.workspaceIds));
  }
  return switches;
}
