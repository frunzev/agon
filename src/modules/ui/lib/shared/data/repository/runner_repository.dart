import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter/foundation.dart';

abstract interface class RunnerRepository implements Listenable {
  List<Runner> listRunners();

  Runner findRunner(DeviceId deviceId);

  Future<RunnerLink> checkLink(DeviceId deviceId);

  Future<Runner> pauseRunner(DeviceId deviceId);

  Future<Runner> resumeRunner(DeviceId deviceId);

  List<PlaceOffer>? findThisDeviceOffers();

  String? findThisRunnerProblem();

  Future<void> turnSandboxOn();

  Future<void> turnSandboxOff();

  Future<void> buildRunnerImage();
}
