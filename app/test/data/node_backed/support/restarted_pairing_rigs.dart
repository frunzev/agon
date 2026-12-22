import 'dart:math';

import 'node_backed_pairing_rig.dart';

const int _largestRestarts = 3;

Future<PairingRig> openPairingRigAfterRestarts(Random random) async {
  final PairingRig rig = buildPairingRig(pollsBeforeJoin: 0);
  final int restarts = 1 + random.nextInt(_largestRestarts);
  for (int start = 0; start < restarts; start += 1) {
    await startAndWaitForRequest(rig);
  }
  return rig;
}
