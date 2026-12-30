import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_inputs.dart';
import '../../../support/sample_runners.dart';

AppServerStatus _loseServer({
  required Set<DeviceId> answeringDevices,
  DeviceId? serverDeviceId,
}) {
  return AppServerStatus(
    address: galleryAppServerStatus.address,
    state: AppServerState.unreachable,
    lastConnectedAt: galleryAppServerStatus.lastConnectedAt,
    retryInterval: galleryAppServerStatus.retryInterval,
    answeringDevices: answeringDevices,
    deviceId: serverDeviceId,
  );
}

Set<DeviceId> _randomOtherDevices(Random random, DeviceId deviceId) {
  return <DeviceId>{
    for (final Runner runner in randomRunners(random))
      if (runner.deviceId != deviceId) runner.deviceId,
  };
}

void main() {
  test('test_find_runner_reach_property_offline_runners_stay_offline', () {
    final Random random = seededRandom(931101);

    for (final Runner runner in generateRunners(random)) {
      final Runner offlineRunner = buildOfflineRunner(runner);

      final RunnerReach reach = findRunnerReach(
        runner: offlineRunner,
        server: randomServerStatusFor(random, <Runner>[offlineRunner]),
      );

      expect(reach, RunnerReach.offline);
    }
  });

  test('test_find_runner_reach_property_server_reaches_every_online', () {
    final Random random = seededRandom(931102);

    for (final Runner runner in generateRunners(random)) {
      final RunnerReach reach = findRunnerReach(
        runner: buildOnlineRunner(runner),
        server: galleryAppServerStatus,
      );

      expect(reach, RunnerReach.reachable);
    }
  });

  test('test_find_runner_reach_property_only_its_own_answer_helps', () {
    final Random random = seededRandom(931103);

    for (final Runner runner in generateRunners(random)) {
      final Runner onlineRunner = buildOnlineRunner(runner);
      final Set<DeviceId> others = _randomOtherDevices(
        random,
        runner.deviceId,
      );

      final RunnerReach reachWhenOthersAnswer = findRunnerReach(
        runner: onlineRunner,
        server: _loseServer(answeringDevices: others),
      );
      final RunnerReach reachWhenItAnswers = findRunnerReach(
        runner: onlineRunner,
        server: _loseServer(
          answeringDevices: <DeviceId>{...others, runner.deviceId},
        ),
      );

      expect(reachWhenOthersAnswer, RunnerReach.unreachable);
      expect(reachWhenItAnswers, RunnerReach.reachable);
    }
  });

  test('test_find_runner_reach_property_a_silent_server_takes_its_runner', () {
    final Random random = seededRandom(931104);

    for (final Runner runner in generateRunners(random)) {
      final Runner onlineRunner = buildOnlineRunner(runner);
      final Set<DeviceId> others = _randomOtherDevices(
        random,
        runner.deviceId,
      );
      final bool isOnServer = others.isEmpty || random.nextBool();

      final RunnerReach reach = findRunnerReach(
        runner: onlineRunner,
        server: _loseServer(
          answeringDevices: <DeviceId>{...others, runner.deviceId},
          serverDeviceId: isOnServer ? runner.deviceId : others.first,
        ),
      );

      expect(
        reach,
        isOnServer ? RunnerReach.unreachable : RunnerReach.reachable,
      );
    }
  });
}
