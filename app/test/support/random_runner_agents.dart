import 'dart:math';

import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';

import 'random_inputs.dart';

const int _mostRunners = 4;
const int _mostSlots = 5;

Runner randomReportingRunner(Random random, DeviceId deviceId) {
  final int slotsTotal = 1 + random.nextInt(_mostSlots);
  return Runner(
    deviceId: deviceId,
    labels: <String>[
      if (random.nextBool()) 'mac',
      if (random.nextBool()) 'gpu',
    ],
    slotsTotal: slotsTotal,
    slotsBusy: random.nextInt(slotsTotal + 1),
    link: RunnerLink.direct,
    online: random.nextBool(),
    acceptingNewRuns: random.nextBool(),
    offers: const <AgentPlace>[AgentPlace.container],
    allowedHosts: const <String>[],
    agents: <RunnerAgent>[
      for (final AgentKind agent in AgentKind.values)
        if (random.nextBool())
          RunnerAgent(
            agent: agent,
            place: AgentPlace.container,
            state: pickOne(random, AgentLoginState.values),
          ),
    ],
  );
}

List<Runner> randomReportingRunners(Random random) {
  final int count = random.nextInt(_mostRunners);
  return <Runner>[
    for (int i = 0; i < count; i += 1)
      randomReportingRunner(random, DeviceId('runner-$i')),
  ];
}
