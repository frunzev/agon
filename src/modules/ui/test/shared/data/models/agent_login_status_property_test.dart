import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner_agent.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';

void main() {
  test('test_find_login_property_reads_only_the_own_state', () {
    final Random random = seededRandom(1812201);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = randomStatusWithExtraLogins(random);

      for (final AgentKind agent in AgentKind.values) {
        expect(
          status.findLogin(AgentSubscription(agent)),
          status.findLocalLogin(agent),
        );
      }
      for (final RunnerAgent extra in status.extraLogins) {
        expect(status.findLogin(extra.subscription), extra.state);
      }
    }
  });

  test('test_find_login_property_an_unlisted_one_is_unknown', () {
    final Random random = seededRandom(1812202);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = randomStatusWithExtraLogins(random);
      final AgentSubscription asked = randomSubscription(random);
      final bool isListed = status.extraLogins.any(
        (RunnerAgent extra) => extra.subscription == asked,
      );

      if (!asked.isFirst && !isListed) {
        expect(status.findLogin(asked), AgentLoginState.unknown);
      }
    }
  });
}
