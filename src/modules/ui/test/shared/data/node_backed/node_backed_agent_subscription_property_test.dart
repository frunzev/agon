import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';
import 'support/node_backed_agent_login_rig.dart';

void main() {
  test('test_open_terminal_property_names_the_subscription', () async {
    final Random random = seededRandom(1820301);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginRig rig = buildAgentLoginRig(
        pollInterval: slowLoginPolling,
      );
      final AgentSubscription wanted = randomSubscription(random);

      await rig.repository.openTerminal(
        wanted.agent,
        AgentPlace.localProcess,
        subscriptionNumber: wanted.number,
      );

      expect(rig.repository.findTerminal()?.subscription, wanted);
      await rig.repository.closeTerminal();
    }
  });

  test('test_remove_subscription_property_only_that_one_goes', () async {
    final Random random = seededRandom(1820302);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginRig rig = buildAgentLoginRig(
        pollInterval: slowLoginPolling,
      );
      final Set<AgentSubscription> added = <AgentSubscription>{
        for (int count = 0; count < 4; count += 1)
          AgentSubscription(
            pickOne(random, AgentKind.values),
            2 + random.nextInt(4),
          ),
      };
      for (final AgentSubscription extra in added) {
        rig.node.extraLogins.add(<String, Object?>{
          'agent': extra.agent.wireName,
          'subscription': extra.number,
          'place': 'local_process',
          'state': 'logged_in',
        });
      }
      rig.node
        ..claudeLogin = 'logged_in'
        ..codexLogin = 'logged_in'
        ..geminiLogin = 'logged_in';
      final AgentSubscription removed = pickOne(random, <AgentSubscription>[
        ...added,
        for (final AgentKind agent in AgentKind.values)
          AgentSubscription(agent),
      ]);

      final RemovedLogin extraOutcome = pickOne(random, RemovedLogin.values);
      rig.node.removedLogin = extraOutcome.wireName;

      final RemovedLogin outcome = await rig.repository.removeSubscription(
        removed,
        AgentPlace.localProcess,
      );

      expect(outcome, removed.isFirst ? RemovedLogin.ended : extraOutcome);
      for (final AgentKind agent in AgentKind.values) {
        final bool isRemoved = removed == AgentSubscription(agent);
        expect(
          rig.repository.findStatus()!.findLocalLogin(agent),
          isRemoved ? AgentLoginState.notLoggedIn : AgentLoginState.loggedIn,
        );
      }
      expect(<AgentSubscription>{
        for (final RunnerAgent extra
            in rig.repository.findStatus()!.extraLogins)
          extra.subscription,
      }, added.difference(<AgentSubscription>{removed}));
    }
  });

  test('test_remove_subscription_property_each_place_keeps_its_own', () async {
    final Random random = seededRandom(1820303);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginRig rig = buildAgentLoginRig(
        pollInterval: slowLoginPolling,
      );
      final AgentSubscription both = AgentSubscription(
        pickOne(random, AgentKind.values),
        2 + random.nextInt(4),
      );
      for (final (List<Map<String, Object?>> kept, AgentPlace place)
          in <(List<Map<String, Object?>>, AgentPlace)>[
            (rig.node.extraLogins, AgentPlace.localProcess),
            (rig.node.containerLogins, AgentPlace.container),
          ]) {
        kept.add(<String, Object?>{
          'agent': both.agent.wireName,
          'subscription': both.number,
          'place': place.wireName,
          'state': 'logged_in',
        });
      }
      final AgentPlace emptied = pickOne(random, AgentPlace.values);

      await rig.repository.removeSubscription(both, emptied);

      final AgentLoginStatus status = rig.repository.findStatus()!;
      for (final AgentPlace place in AgentPlace.values) {
        expect(
          status.findLogin(both, place),
          place == emptied
              ? AgentLoginState.unknown
              : AgentLoginState.loggedIn,
        );
      }
    }
  });
}
