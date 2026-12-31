import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';

const AgentPlace _thisComputer = AgentPlace.localProcess;

void main() {
  test('test_describe_agent_login_title_property_no_two_subscriptions_'
      'share_one', () {
    final Random random = seededRandom(1812101);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentSubscription first = randomSubscription(random);
      final AgentSubscription second = randomSubscription(random);
      final AgentPlace place = pickOne(random, AgentPlace.values);

      final String firstTitle = describeAgentLoginTitle(
        subscription: first,
        place: place,
      );
      final String secondTitle = describeAgentLoginTitle(
        subscription: second,
        place: place,
      );

      expect(firstTitle, startsWith('${first.label} '));
      expect(firstTitle == secondTitle, first == second);
    }
  });

  test('test_describe_terminal_label_property_no_two_subscriptions_'
      'share_one', () {
    final Random random = seededRandom(1812102);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentSubscription first = randomSubscription(random);
      final AgentSubscription second = randomSubscription(random);

      final String firstLabel = describeTerminalLabel(first);
      final String secondLabel = describeTerminalLabel(second);

      expect(firstLabel, '${first.label} login');
      expect(firstLabel == secondLabel, first == second);
    }
  });

  test('test_describe_agent_login_property_reads_only_the_own_login', () {
    final Random random = seededRandom(1812103);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = randomStatusWithExtraLogins(random);
      final AgentSubscription subscription = randomSubscription(random);
      final AgentLoginState state = status.findLogin(
        subscription,
        _thisComputer,
      );

      final AgentLoginDescription description = describeAgentLogin(
        subscription: subscription,
        place: _thisComputer,
        status: status,
      );

      final String expectedName = state == AgentLoginState.notInstalled
          ? subscription.agent.label
          : subscription.label;
      expect(description.isReady, state == AgentLoginState.loggedIn);
      expect(description.detail, contains(expectedName));
    }
  });

  test('test_choose_agent_login_actions_property_offers_a_login_exactly_'
      'to_who_has_none', () {
    final Random random = seededRandom(1812104);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginStatus status = randomStatusWithExtraLogins(random);
      final AgentSubscription subscription = randomSubscription(random);
      final bool isLoggedOut =
          status.findLogin(subscription, _thisComputer) ==
          AgentLoginState.notLoggedIn;

      final List<AgentLoginAction> actions = chooseAgentLoginActions(
        subscription: subscription,
        place: _thisComputer,
        status: status,
      );

      expect(actions, <AgentLoginAction>[
        if (isLoggedOut) AgentLoginAction.logIn,
      ]);
    }
  });
}
