import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_runners.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/presentation/runner_text.dart';

import 'random_inputs.dart';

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

Runner randomRunnerForDevice(Random random, DeviceId deviceId) {
  final Runner shape = randomRunner(random);
  return Runner(
    deviceId: deviceId,
    labels: shape.labels,
    slotsTotal: shape.slotsTotal,
    slotsBusy: shape.slotsBusy,
    link: shape.link,
    online: shape.online,
    acceptingNewRuns: shape.acceptingNewRuns,
    offers: shape.offers,
    allowedHosts: shape.allowedHosts,
  );
}

typedef RunnerInReach = ({Runner runner, RunnerReach reach});

Iterable<RunnerInReach> generateRunnersInReach(Random random) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    final Runner runner = randomRunner(random);
    final RunnerReach reach = pickOne(random, RunnerReach.values);
    yield (runner: runner, reach: reach);
  }
}

typedef RunnerUnderServer = ({Runner runner, AppServerState serverState});

Iterable<RunnerUnderServer> generateRunnersUnderServers(Random random) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    final Runner runner = randomRunner(random);
    final AppServerState serverState = pickOne(random, AppServerState.values);
    yield (runner: runner, serverState: serverState);
  }
}

Runner buildOnlineRunnerOn(DeviceId deviceId) {
  final Runner base = galleryRunners.first;
  return Runner(
    deviceId: deviceId,
    labels: base.labels,
    slotsTotal: base.slotsTotal,
    slotsBusy: 0,
    link: RunnerLink.direct,
    online: true,
    acceptingNewRuns: true,
    offers: AgentPlace.values,
    allowedHosts: base.allowedHosts,
  );
}
