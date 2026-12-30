import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../../../../support/fakes.dart';
import '../../../../support/random_inputs.dart';

const DeviceId deviceTestThisDevice = DeviceId('this-device');
const int _largestOtherDeviceCount = 5;
const int _largestWorkspaceCount = 3;

const List<WorkspaceId> sampleDeviceWorkspaceIds = <WorkspaceId>[
  WorkspaceId('workspace-acme'),
  WorkspaceId('workspace-personal'),
  WorkspaceId('workspace-lab'),
  WorkspaceId('workspace-ünïcødé'),
];

List<WorkspaceId> randomDeviceWorkspaces(Random random) {
  final Set<WorkspaceId> workspaces = <WorkspaceId>{};
  final int count = random.nextInt(_largestWorkspaceCount);
  for (int i = 0; i < count; i += 1) {
    workspaces.add(pickOne(random, sampleDeviceWorkspaceIds));
  }
  return workspaces.toList();
}

Device randomDeviceWithId(
  Random random,
  DeviceId deviceId, {
  required bool isRevoked,
}) {
  final List<WorkspaceId> workspaces = randomDeviceWorkspaces(random);
  return Device(
    id: deviceId,
    name: randomText(random),
    role: pickOne(random, DeviceRole.values),
    kind: pickOne(random, DeviceKind.values),
    keyKind: pickOne(random, HardwareKeyKind.values),
    signingPublicKey: <int>[random.nextInt(256)],
    sealingPublicKey: <int>[random.nextInt(256)],
    workspaces: workspaces,
    workspacesNamedByServer: workspaces,
    pairedAt: randomUtcMoment(random),
    approvedBy: random.nextBool() ? null : deviceTestThisDevice,
    lastSeen: randomUtcMoment(random),
    revoked: isRevoked,
  );
}

List<Device> randomDeviceSeeds(Random random) {
  final List<Device> others = <Device>[];
  final int otherCount = random.nextInt(_largestOtherDeviceCount);
  for (int i = 0; i < otherCount; i += 1) {
    final DeviceId deviceId = DeviceId('device-$i-${randomText(random)}');
    others.add(
      randomDeviceWithId(random, deviceId, isRevoked: random.nextBool()),
    );
  }

  final Device thisDevice = randomDeviceWithId(
    random,
    deviceTestThisDevice,
    isRevoked: false,
  );
  final int thisDevicePlace = random.nextInt(others.length + 1);
  others.insert(thisDevicePlace, thisDevice);
  return others;
}

FakeDeviceRepository buildDeviceRepository(List<Device> seeds) {
  return FakeDeviceRepository(
    devices: seeds,
    currentDeviceId: deviceTestThisDevice,
    peerAddressProblem: null,
    gitlessFolderPaths: const <String>{},
  );
}
