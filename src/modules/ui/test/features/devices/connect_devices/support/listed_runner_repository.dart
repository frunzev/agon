import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:flutter/foundation.dart';

import 'random_devices_page.dart';

final class ListedRunnerRepository extends ChangeNotifier
    implements RunnerRepository {
  ListedRunnerRepository(this.runners);

  final List<Runner> runners;

  @override
  List<Runner> listRunners() => runners;

  @override
  Runner findRunner(DeviceId deviceId) {
    return runners.firstWhere((Runner runner) => runner.deviceId == deviceId);
  }

  @override
  Future<Runner> pauseRunner(DeviceId deviceId) {
    throw UnsupportedError('This listing cannot pause runners');
  }

  @override
  Future<Runner> resumeRunner(DeviceId deviceId) {
    throw UnsupportedError('This listing cannot resume runners');
  }

  @override
  Future<RunnerLink> checkLink(DeviceId deviceId) {
    throw UnsupportedError('This listing cannot check links');
  }

  @override
  List<PlaceOffer>? findThisDeviceOffers() => null;

  @override
  String? findThisRunnerProblem() => null;

  @override
  Future<void> turnSandboxOn() {
    throw UnsupportedError('This listing cannot turn the sandbox on');
  }

  @override
  Future<void> turnSandboxOff() {
    throw UnsupportedError('This listing cannot turn the sandbox off');
  }

  @override
  Future<void> buildRunnerImage() {
    throw UnsupportedError('This listing cannot build images');
  }
}

Runner randomOnlineRunnerOn(Random random, DeviceId deviceId) {
  final Runner template = randomRunnerOn(random, deviceId);
  return Runner(
    deviceId: deviceId,
    labels: template.labels,
    slotsTotal: template.slotsTotal,
    slotsBusy: template.slotsBusy,
    link: template.link,
    online: true,
    acceptingNewRuns: template.acceptingNewRuns,
    offers: template.offers,
    allowedHosts: template.allowedHosts,
  );
}
