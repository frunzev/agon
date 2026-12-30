import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/known_subscriptions.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';

void main() {
  test('test_label_property_every_subscription_has_its_own_name', () {
    final Random random = seededRandom(1820101);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentSubscription first = randomSubscription(random);
      final AgentSubscription second = randomSubscription(random);

      expect(first == second, first.label == second.label);
      expect(first.label == first.agent.label, first.isFirst);
      expect(first.label, startsWith(first.agent.label));
    }
  });

  test('test_list_known_subscriptions_property_names_each_one_once', () {
    final Random random = seededRandom(1820102);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = randomReportingRunners(random);
      final AgentKind agent = pickOne(random, AgentKind.values);
      final Set<AgentSubscription> reported = <AgentSubscription>{
        for (final Runner runner in runners)
          for (final RunnerAgent listed in runner.agents)
            if (listed.agent == agent) listed.subscription,
      };

      final List<AgentSubscription> known = listKnownSubscriptions(
        agent,
        runners,
      );

      expect(known.first, AgentSubscription(agent));
      expect(known.toSet(), <AgentSubscription>{known.first, ...reported});
      for (int next = 1; next < known.length; next += 1) {
        expect(known[next].number, greaterThan(known[next - 1].number));
      }
    }
  });

  test('test_find_next_subscription_property_takes_the_lowest_free_one', () {
    final Random random = seededRandom(1820103);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentKind agent = pickOne(random, AgentKind.values);
      final List<AgentSubscription> taken = <AgentSubscription>[
        for (int count = random.nextInt(6); count > 0; count -= 1)
          randomSubscription(random),
      ];

      final AgentSubscription next = findNextSubscription(
        agent: agent,
        taken: taken,
      );

      expect(next.agent, agent);
      expect(next.isFirst, isFalse);
      expect(taken, isNot(contains(next)));
      for (int number = 2; number < next.number; number += 1) {
        expect(taken, contains(AgentSubscription(agent, number)));
      }
    }
  });
}
