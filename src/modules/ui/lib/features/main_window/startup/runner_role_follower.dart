import 'dart:async';

import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';

final class RunnerRoleFollower {
  RunnerRoleFollower({
    required this.runnerPresence,
    required this.deviceRepository,
  }) : _followedRole = deviceRepository.currentDevice().role;

  final RunnerPresence runnerPresence;
  final DeviceRepository deviceRepository;
  DeviceRole _followedRole;

  void start() => deviceRepository.addListener(_followRole);

  void _followRole() {
    final DeviceRole role = deviceRepository.currentDevice().role;
    if (role == _followedRole) {
      return;
    }
    _followedRole = role;

    if (roleRunsTasks(role)) {
      unawaited(runnerPresence.keepForRole(role));
    } else {
      unawaited(runnerPresence.remove());
    }
  }
}
