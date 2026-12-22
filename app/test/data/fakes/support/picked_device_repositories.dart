import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/device.dart';

import '../../../support/random_inputs.dart';
import 'device_inputs.dart';
import 'notification_counter.dart';

typedef RevokedPick = ({PickedDevice picked, Device revoked});

typedef PickedDevice = ({
  FakeDeviceRepository repository,
  NotificationCounter notifications,
  List<Device> seeds,
  Device device,
});

PickedDevice _pickFrom(CountedDevices counted, Device device) {
  return (
    repository: counted.repository,
    notifications: counted.notifications,
    seeds: counted.seeds,
    device: device,
  );
}

PickedDevice? buildRepositoryWithActiveOtherDevice(Random random) {
  final CountedDevices counted = buildCountedDeviceRepository(random);
  final Device? device = pickActiveOtherDevice(random, counted.seeds);
  if (device == null) {
    return null;
  }
  return _pickFrom(counted, device);
}

PickedDevice? buildRepositoryWithWorkspaceMember(Random random) {
  final CountedDevices counted = buildCountedDeviceRepository(random);
  final Device device = pickOne(random, counted.seeds);
  if (device.workspaces.isEmpty) {
    return null;
  }
  return _pickFrom(counted, device);
}

void expectPickedDeviceUntouched(PickedDevice picked) {
  expect(picked.repository.findDevice(picked.device.id), same(picked.device));
  expect(picked.notifications.count, 0);
}

Future<RevokedPick?> revokeRandomActiveOtherDevice(Random random) async {
  final PickedDevice? picked = buildRepositoryWithActiveOtherDevice(random);
  if (picked == null) {
    return null;
  }
  final Device revoked = await picked.repository.revokeDevice(
    picked.device.id,
  );
  return (picked: picked, revoked: revoked);
}

void expectRevokedKeepingWorkspaces(RevokedPick revoking) {
  final Device target = revoking.picked.device;
  expect(revoking.revoked.revoked, isTrue);
  expect(revoking.revoked.workspaces, orderedEquals(target.workspaces));
}
