import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/container_logins.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';

void main() {
  test('test_find_login_property_reads_only_the_own_state', () {
    final Random random = seededRandom(1812201);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = randomStatusWithExtraLogins(random);

      for (final AgentKind agent in AgentKind.values) {
        expect(
          status.findLogin(AgentSubscription(agent), AgentPlace.localProcess),
          status.findLocalLogin(agent),
        );
      }
      for (final RunnerAgent extra in status.extraLogins) {
        expect(
          status.findLogin(extra.subscription, AgentPlace.localProcess),
          extra.state,
        );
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
        expect(
          status.findLogin(asked, AgentPlace.localProcess),
          AgentLoginState.unknown,
        );
      }
    }
  });

  test('test_find_login_property_the_sandbox_knows_only_its_own', () {
    final Random random = seededRandom(1812203);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus outside = randomStatusWithExtraLogins(random);
      final AgentSubscription kept = randomSubscription(random);
      final AgentLoginState state = pickOne(random, AgentLoginState.values);
      final AgentLoginStatus status = AgentLoginStatus(
        claudeLogin: outside.claudeLogin,
        codexLogin: outside.codexLogin,
        containerCredential: null,
        containerLogins: <RunnerAgent>[buildContainerLogin(kept, state)],
        extraLogins: outside.extraLogins,
      );
      final AgentSubscription asked = randomSubscription(random);

      expect(
        status.findLogin(asked, AgentPlace.container),
        asked == kept ? state : AgentLoginState.unknown,
      );
    }
  });

  test('test_list_extra_logins_property_never_lists_a_first_one', () {
    final Random random = seededRandom(1812204);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RunnerAgent> kept = <RunnerAgent>[
        for (int count = 0; count < 4; count += 1)
          buildContainerLogin(
            randomSubscription(random),
            AgentLoginState.loggedIn,
          ),
      ];
      final AgentLoginStatus status = AgentLoginStatus(
        claudeLogin: AgentLoginState.unknown,
        containerCredential: null,
        containerLogins: kept,
      );

      expect(status.listExtraLogins(AgentPlace.container), <RunnerAgent>[
        for (final RunnerAgent login in kept)
          if (!login.subscription.isFirst) login,
      ]);
      expect(status.listExtraLogins(AgentPlace.localProcess), isEmpty);
    }
  });
}
