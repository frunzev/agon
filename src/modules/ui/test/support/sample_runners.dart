import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';

import '../shared/bridge/support/random_moments.dart';
import 'gallery/gallery_runners.dart';
import 'random_inputs.dart';

const String _serverAddress = 'relay.acme.dev';
const int _longestRetrySeconds = 120;

Runner randomRunner(Random random) {
  final Runner base = pickOne(random, galleryRunners);
  final int slotsTotal = random.nextInt(5);

  return Runner(
    deviceId: base.deviceId,
    labels: base.labels,
    slotsTotal: slotsTotal,
    slotsBusy: slotsTotal == 0 ? 0 : random.nextInt(slotsTotal + 1),
    link: pickOne(random, RunnerLink.values),
    online: random.nextBool(),
    acceptingNewRuns: random.nextBool(),
    offers: <AgentPlace>[
      for (final AgentPlace place in AgentPlace.values)
        if (random.nextBool()) place,
    ],
    allowedHosts: base.allowedHosts,
  );
}

List<Runner> randomRunners(Random random) {
  return <Runner>[
    for (int index = 0; index < random.nextInt(6); index += 1)
      randomRunner(random),
  ];
}

AppServerStatus randomServerStatusFor(Random random, List<Runner> runners) {
  return AppServerStatus(
    address: _serverAddress,
    state: pickOne(random, AppServerState.values),
    lastConnectedAt: randomOptionalMoment(random),
    retryInterval: Duration(seconds: 1 + random.nextInt(_longestRetrySeconds)),
    answeringDevices: <DeviceId>{
      for (final Runner runner in runners)
        if (random.nextBool()) runner.deviceId,
    },
  );
}

Iterable<Runner> generateRunners(Random random) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    yield randomRunner(random);
  }
}

Runner buildOnlineRunner(Runner runner) => _withPresence(runner, true);

Runner buildOfflineRunner(Runner runner) => _withPresence(runner, false);

Runner _withPresence(Runner runner, bool isOnline) {
  return Runner(
    deviceId: runner.deviceId,
    labels: runner.labels,
    slotsTotal: runner.slotsTotal,
    slotsBusy: runner.slotsBusy,
    link: runner.link,
    online: isOnline,
    acceptingNewRuns: runner.acceptingNewRuns,
    offers: runner.offers,
    allowedHosts: runner.allowedHosts,
  );
}

Runner buildOnlineRunnerOn(DeviceId deviceId) {
  final Runner base = galleryRunners.first;
  return Runner(
    deviceId: deviceId,
    labels: base.labels,
    slotsTotal: base.slotsTotal,
    slotsBusy: 0,
    link: RunnerLink.localNetwork,
    online: true,
    acceptingNewRuns: true,
    offers: AgentPlace.values,
    allowedHosts: base.allowedHosts,
  );
}
