import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/agent_standing.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';

bool _reportsCertainAbsence(
  List<Runner> runners,
  AgentSubscription subscription,
) {
  final List<AgentLoginState> states = <AgentLoginState>[
    for (final Runner runner in runners)
      for (final RunnerAgent reported in runner.agents)
        if (reported.subscription == subscription) reported.state,
  ];
  if (states.isEmpty) {
    return !subscription.isFirst;
  }
  return !states.contains(AgentLoginState.unknown);
}

void main() {
  test(
    'test_find_agent_standing_property_only_a_known_absence_is_not_added',
    () {
      final Random random = seededRandom(1700101);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<Runner> runners = randomReportingRunners(random);
        final AgentSubscription subscription = randomSubscription(random);
        final bool canRunSomewhere = runners.any(
          (Runner runner) => runner.canRun(subscription),
        );

        final AgentStanding standing = findAgentStanding(
          subscription: subscription,
          runners: runners,
        );

        expect(standing == AgentStanding.added, canRunSomewhere);
        expect(
          standing == AgentStanding.notAdded,
          !canRunSomewhere && _reportsCertainAbsence(runners, subscription),
        );
      }
    },
  );
}
