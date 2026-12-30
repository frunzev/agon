import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

import '../../../../support/fakes.dart';
import '../../../../support/fixed_clock.dart';
import '../../../../support/gallery/gallery_devices.dart';
import '../../../../support/gallery/gallery_identifiers.dart';
import '../../../../support/gallery/gallery_pairing.dart';
import '../../../../support/random_inputs.dart';
import 'notification_counter.dart';

const Duration pairingLifetime = Duration(minutes: 5);
const List<WorkspaceId> approverWorkspaceIds = <WorkspaceId>[
  GalleryWorkspaceIds.acme,
  GalleryWorkspaceIds.personal,
];
const String _deviceNameAlphabet = 'abcdefghijklmnopqrstuvwxyz0123456789-';
const int _longestDeviceName = 12;
const int _largestWorkspaceChoice = 5;
const String _requestCode = '4F7K2-Q9XMD';
const List<String> _requestWords = <String>['maple', 'orbit', 'cinder'];

typedef PairingSetup = ({
  FakePairingRepository pairing,
  FakeDeviceRepository devices,
  NotificationCounter notifications,
  DateTime now,
});

PairingSetup buildPairingSetup({
  required PairingSession? session,
  required PairingRequest? request,
  required DateTime now,
}) {
  final FakeDeviceRepository devices = FakeDeviceRepository(
    devices: galleryDevices,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    peerAddressProblem: null,
    gitlessFolderPaths: const <String>{},
  );
  final FakePairingRepository pairing = FakePairingRepository(
    session: session,
    request: request,
    clock: FixedClock(now),
    deviceRepository: devices,
    joinOutcome: galleryPairingOutcome,
  );
  final NotificationCounter notifications = NotificationCounter();
  pairing.addListener(notifications.record);
  return (
    pairing: pairing,
    devices: devices,
    notifications: notifications,
    now: now,
  );
}

PairingSession liveSessionAt(DateTime now) {
  return PairingSession(
    code: _requestCode,
    serverAddress: galleryPairingSession.serverAddress,
    expiresAt: now.add(pairingLifetime),
  );
}

String randomDeviceName(Random random) {
  final int length = 1 + random.nextInt(_longestDeviceName);
  final StringBuffer name = StringBuffer();
  for (int i = 0; i < length; i += 1) {
    name.write(pickOne(random, _deviceNameAlphabet.split('')));
  }
  return name.toString();
}

PairingRequest randomPairingRequest(Random random) {
  return PairingRequest(
    deviceName: randomDeviceName(random),
    role: pickOne(random, DeviceRole.values),
    keyKind: pickOne(random, HardwareKeyKind.values),
    codeUsed: _requestCode,
    fingerprintWords: _requestWords,
    link: pickOne(random, <RunnerLink?>[null, ...RunnerLink.values]),
    replacedDeviceName: random.nextBool() ? 'home-pc' : null,
  );
}

List<WorkspaceId> randomApproverWorkspaces(Random random) {
  final int count = 1 + random.nextInt(_largestWorkspaceChoice);
  return <WorkspaceId>[
    for (int i = 0; i < count; i += 1) pickOne(random, approverWorkspaceIds),
  ];
}
