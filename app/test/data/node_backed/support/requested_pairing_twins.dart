import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/pairing.dart';

import '../../fakes/support/pairing_inputs.dart';
import '../../repository/support/pairing_contract_rigs.dart';
import 'node_backed_pairing_rig.dart';

typedef RequestedPairingTwins = ({
  PairingRig rig,
  PairingSession session,
  FakePairingRepository fake,
});

Future<RequestedPairingTwins> openRequestedPairingTwins(Random random) async {
  final PairingRig rig = buildPairingRig(pollsBeforeJoin: 0);
  await startAndWaitForRequest(rig);
  final PairingSession session = rig.repository.findActiveSession()!;
  final FakePairingRepository fake = buildContractFakePairing(
    clock: rig.clock,
    session: session,
    request: randomPairingRequest(random),
  );
  return (rig: rig, session: session, fake: fake);
}
