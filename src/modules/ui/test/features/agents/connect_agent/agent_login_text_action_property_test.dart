import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/presentation/support/plain_shown_text.dart';
import '../../../support/random_inputs.dart';
import '../run_agent/agent_login_probe.dart';

const String _claudeCodeName = 'Claude Code';
const String _sandboxWord = 'sandbox';
const List<AgentLoginAction> _setUpActions = <AgentLoginAction>[
  AgentLoginAction.logIn,
  AgentLoginAction.connect,
  AgentLoginAction.useApiKey,
];
const Map<AgentLoginAction, String> _actionWordsInDetail =
    <AgentLoginAction, String>{
      AgentLoginAction.logIn: 'Log in',
      AgentLoginAction.connect: 'Connect',
      AgentLoginAction.useApiKey: 'API key',
    };
const Map<AgentLoginAction, String> _exportedActionLabels =
    <AgentLoginAction, String>{
      AgentLoginAction.logIn: logInLabel,
      AgentLoginAction.connect: 'Connect Claude Code',
      AgentLoginAction.useApiKey: useApiKeyLabel,
      AgentLoginAction.disconnect: disconnectLabel,
    };

List<AgentLoginAction> _chooseActions(
  AgentPlace place,
  AgentLoginStatus status,
) {
  return chooseAgentLoginActions(
    subscription: const AgentSubscription(AgentKind.claudeCode),
    place: place,
    status: status,
  );
}

typedef _ChosenActions = ({
  AgentPlace place,
  AgentLoginStatus status,
  List<AgentLoginAction> actions,
});

List<_ChosenActions> _chooseActionsForRandomStatuses(Random random) {
  final List<_ChosenActions> choices = <_ChosenActions>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    final AgentPlace place = pickOne(random, AgentPlace.values);
    final AgentLoginStatus status = randomLoginStatus(random);
    final List<AgentLoginAction> actions = _chooseActions(place, status);
    choices.add((place: place, status: status, actions: actions));
  }
  return choices;
}

void main() {
  test('test_choose_agent_login_actions_property_set_up_only_when_not_'
      'ready', () {
    final Random random = seededRandom(91601);

    for (final (
          :AgentPlace place,
          :AgentLoginStatus status,
          :List<AgentLoginAction> actions,
        )
        in _chooseActionsForRandomStatuses(random)) {
      final bool isReady = describeAgentLogin(
        subscription: const AgentSubscription(AgentKind.claudeCode),
        place: place,
        status: status,
      ).isReady;

      final bool offersSetUp = actions.any(_setUpActions.contains);
      final bool offersDisconnect = actions.contains(
        AgentLoginAction.disconnect,
      );
      expect(offersSetUp && isReady, isFalse);
      expect(offersDisconnect, isReady && place == AgentPlace.container);
    }
  });

  test('test_choose_agent_login_actions_property_never_repeats_an_'
      'action', () {
    final Random random = seededRandom(91602);

    for (final (:AgentPlace place, status: _, :List<AgentLoginAction> actions)
        in _chooseActionsForRandomStatuses(random)) {
      expect(actions.toSet().length, actions.length);
      if (place == AgentPlace.container) {
        expect(actions, isNotEmpty);
      }
    }
  });

  test('test_choose_agent_login_actions_property_the_detail_names_the_'
      'first_step', () {
    final Random random = seededRandom(91603);

    for (final (
          :AgentPlace place,
          :AgentLoginStatus status,
          :List<AgentLoginAction> actions,
        )
        in _chooseActionsForRandomStatuses(random)) {
      final String detail = describeAgentLogin(
        subscription: const AgentSubscription(AgentKind.claudeCode),
        place: place,
        status: status,
      ).detail;

      final String? firstStepWords = actions.isEmpty
          ? null
          : _actionWordsInDetail[actions.first];

      if (firstStepWords != null) {
        expect(detail, contains(firstStepWords));
      }
    }
  });

  test('test_describe_agent_login_title_property_is_a_plain_label_unique_'
      'per_place', () {
    final Random random = seededRandom(91604);
    final Set<String> titles = <String>{};

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentPlace place = pickOne(random, AgentPlace.values);

      final String title = describeAgentLoginTitle(
        subscription: const AgentSubscription(AgentKind.claudeCode),
        place: place,
      );

      expectPlainLabel(title);
      expect(title, startsWith(_claudeCodeName));
      titles.add(title);
    }

    expect(titles.length, AgentPlace.values.length);
  });

  test('test_describe_agent_login_title_property_names_the_sandbox_only_'
      'for_it', () {
    for (final AgentPlace place in AgentPlace.values) {
      final String title = describeAgentLoginTitle(
        subscription: const AgentSubscription(AgentKind.claudeCode),
        place: place,
      );

      expect(title.contains(_sandboxWord), place == AgentPlace.container);
    }
  });

  test('test_describe_agent_login_action_property_is_a_plain_label_unique_'
      'per_action', () {
    final Random random = seededRandom(91605);
    final Set<String> labels = <String>{};

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentLoginAction action = pickOne(random, AgentLoginAction.values);

      final String label = describeClaudeAction(action);

      expectPlainLabel(label);
      expect(describeClaudeAction(action), label);
      labels.add(label);
    }

    expect(labels.length, AgentLoginAction.values.length);
  });

  test('test_describe_agent_login_action_property_connecting_names_the_'
      'agent', () {
    for (final AgentKind agent in AgentKind.values) {
      final String label = describeAgentLoginAction(
        AgentLoginAction.connect,
        agent,
      );

      expect(label, endsWith(agent.label));
      expect(label, describeConnectLabel(agent));
    }
  });

  test('test_describe_agent_login_action_property_matches_the_labels_used_'
      'elsewhere', () {
    for (final AgentLoginAction action in AgentLoginAction.values) {
      final String label = describeClaudeAction(action);

      expect(label, _exportedActionLabels[action]);
    }
  });
}
