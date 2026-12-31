import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:flutter/foundation.dart';

final class StoppingRunnerRepository extends ChangeNotifier
    implements RunnerRepository {
  StoppingRunnerRepository(List<Runner> runners)
    : _runners = List<Runner>.unmodifiable(runners);

  List<Runner> _runners;

  void stop(DeviceId deviceId) {
    _runners = <Runner>[
      for (final Runner runner in _runners)
        if (runner.deviceId == deviceId)
          Runner(
            deviceId: runner.deviceId,
            labels: runner.labels,
            slotsTotal: runner.slotsTotal,
            slotsBusy: runner.slotsBusy,
            link: RunnerLink.unreachable,
            online: false,
            acceptingNewRuns: runner.acceptingNewRuns,
            offers: runner.offers,
            allowedHosts: runner.allowedHosts,
            agents: runner.agents,
          )
        else
          runner,
    ];
    notifyListeners();
  }

  @override
  List<Runner> listRunners() => _runners;

  @override
  Runner findRunner(DeviceId deviceId) {
    return _runners.singleWhere(
      (Runner runner) => runner.deviceId == deviceId,
    );
  }

  @override
  Future<Runner> pauseRunner(DeviceId deviceId) async => findRunner(deviceId);

  @override
  Future<Runner> resumeRunner(DeviceId deviceId) async => findRunner(deviceId);

  @override
  Future<RunnerLink> checkLink(DeviceId deviceId) async {
    return findRunner(deviceId).link;
  }

  @override
  List<PlaceOffer>? findThisDeviceOffers() => null;

  @override
  String? findThisRunnerProblem() => null;

  @override
  Future<void> turnSandboxOn() async {}

  @override
  Future<void> turnSandboxOff() async {}

  @override
  Future<void> buildRunnerImage() async {}
}
