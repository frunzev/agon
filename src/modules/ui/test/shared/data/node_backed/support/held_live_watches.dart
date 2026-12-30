import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import 'live_watch_node.dart';

Future<void> watchRunsThenHoldPolls(
  LiveWatchRig rig,
  List<RunId> runIds,
) async {
  runIds.forEach(rig.watches.watch);
  await rig.settle();
  rig.liveNode.isHoldingPolls = true;
  await rig.settle();
}

const RunId heldLiveRunId = RunId('live-run-0');

Future<LiveWatchRig> openRigHoldingOneRun(Random random) async {
  final LiveWatchRig rig = LiveWatchRig(random);
  await watchRunsThenHoldPolls(rig, const <RunId>[heldLiveRunId]);
  return rig;
}
