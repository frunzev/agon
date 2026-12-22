import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/node_backed.dart';

import '../../../bridge/support/random_catalog_json.dart';
import '../../node_backed/support/simulated_device_node.dart';
import '../../node_backed/support/simulated_node_replies.dart';

const String pairedThisDeviceText = 'this-device';
const int _otherDeviceCountLimit = 5;

typedef FakeAndNodeDevicePair = ({
  FakeDeviceRepository fake,
  NodeBackedDeviceRepository nodeBacked,
});

Future<FakeAndNodeDevicePair> buildFakeAndNodeDevicePair(
  Random random, {
  required String? peerProblem,
}) async {
  final SimulatedDeviceNode simulated = SimulatedDeviceNode(
    thisDeviceId: pairedThisDeviceText,
  );
  final Map<String, Object?> thisDevice = randomDeviceJson(random);
  thisDevice['id'] = pairedThisDeviceText;
  thisDevice['revoked'] = false;
  simulated.devices[pairedThisDeviceText] = thisDevice;
  final int otherCount = random.nextInt(_otherDeviceCountLimit);
  for (int i = 0; i < otherCount; i += 1) {
    simulated.addDeviceFromElsewhere(random);
  }
  simulated.peerProblem = peerProblem;

  final NodeBackedDeviceRepository nodeBacked = NodeBackedDeviceRepository(
    channel: buildSimulatedChannel(simulated.answer),
  );
  await nodeBacked.load();
  final FakeDeviceRepository fake = FakeDeviceRepository(
    devices: nodeBacked.listDevices(),
    currentDeviceId: const DeviceId(pairedThisDeviceText),
    peerAddressProblem: peerProblem,
    gitlessFolderPaths: const <String>{},
  );
  return (fake: fake, nodeBacked: nodeBacked);
}

Future<FakeAndNodeDevicePair> buildFakeAndNodeDevicePairWithoutPeerProblem(
  Random random,
) {
  return buildFakeAndNodeDevicePair(random, peerProblem: null);
}
