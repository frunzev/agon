import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';

import 'device_contract_rigs.dart';
import 'device_membership_checks.dart';

typedef MembershipPick = ({
  DeviceContractWorld world,
  DeviceId deviceId,
  WorkspaceId workspaceId,
});

typedef OtherDevicePick = ({
  DeviceContractWorld world,
  DeviceRepository first,
  Device target,
});

Future<MembershipPick> pickMembershipInRandomWorld(Random random) async {
  final DeviceContractWorld world = await buildMembershipWorld(random);
  final DeviceRepository first = world.implementations.first.repository;
  final DeviceId deviceId = pickDeviceId(random, first);
  final WorkspaceId workspaceId = pickWorkspaceId(random, first);
  return (world: world, deviceId: deviceId, workspaceId: workspaceId);
}

Future<OtherDevicePick> pickOtherDeviceInRandomWorld(Random random) async {
  final DeviceContractWorld world = await buildMembershipWorld(random);
  final DeviceRepository first = world.implementations.first.repository;
  return (world: world, first: first, target: pickOtherDevice(random, first));
}
