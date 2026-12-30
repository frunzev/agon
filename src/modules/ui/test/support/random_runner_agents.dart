import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

import 'random_inputs.dart';

const int _mostRunners = 4;
const int _mostSlots = 5;
const int _mostSubscriptions = 3;
final List<AgentSubscription> _possibleSubscriptions = <AgentSubscription>[
  for (final AgentKind agent in AgentKind.values)
    for (int number = 1; number <= _mostSubscriptions; number += 1)
      AgentSubscription(agent, number),
];

AgentSubscription randomSubscription(Random random) {
  return pickOne(random, _possibleSubscriptions);
}

List<RunnerAgent> _randomExtraLogins(Random random) {
  return <RunnerAgent>[
    for (final AgentSubscription subscription in _possibleSubscriptions)
      if (!subscription.isFirst && random.nextBool())
        RunnerAgent(
          agent: subscription.agent,
          subscriptionNumber: subscription.number,
          place: AgentPlace.localProcess,
          state: pickOne(random, AgentLoginState.values),
        ),
  ];
}

AgentLoginStatus randomStatusWithExtraLogins(Random random) {
  return AgentLoginStatus(
    claudeLogin: pickOne(random, AgentLoginState.values),
    codexLogin: pickOne(random, AgentLoginState.values),
    geminiLogin: pickOne(random, AgentLoginState.values),
    containerCredential: null,
    extraLogins: _randomExtraLogins(random),
  );
}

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
    link: RunnerLink.localNetwork,
    online: random.nextBool(),
    acceptingNewRuns: random.nextBool(),
    offers: const <AgentPlace>[AgentPlace.container],
    allowedHosts: const <String>[],
    agents: <RunnerAgent>[
      for (final AgentSubscription subscription in _possibleSubscriptions)
        if (random.nextBool())
          RunnerAgent(
            agent: subscription.agent,
            subscriptionNumber: subscription.number,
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
