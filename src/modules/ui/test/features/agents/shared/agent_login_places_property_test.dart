import 'dart:math';

import 'package:agent_orchestration/features/agents/shared/agent_login_places.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_runner_agents.dart';
import '../../../support/runner_pages.dart';

void main() {
  test('test_list_agents_with_login_property_docker_knows_only_claude', () {
    for (final AgentPlace place in AgentPlace.values) {
      for (final AgentKind agent in AgentKind.values) {
        final bool canLogIn = place == AgentPlace.localProcess
            ? offeredAgents.contains(agent)
            : agent == AgentKind.claudeCode;

        expect(listAgentsWithLogin(place).contains(agent), canLogIn);
      }
    }
  });

  test('test_find_login_place_property_is_offered_and_knows_the_agent', () {
    final Random random = seededRandom(1810101);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<PlaceOffer> offers = randomPlaceOffers(random);
      final AgentSubscription subscription = randomSubscription(random);
      final Set<AgentPlace> possible = <AgentPlace>{
        for (final AgentPlace place in findOfferedPlaces(offers))
          if (listAgentsWithLogin(place).contains(subscription.agent))
            if (subscription.isFirst || place == AgentPlace.localProcess)
              place,
      };

      final AgentPlace? place = findLoginPlace(subscription, offers);

      if (possible.isEmpty) {
        expect(place, isNull);
      } else {
        expect(possible, contains(place));
      }
    }
  });

  test('test_list_subscriptions_with_login_property_names_each_one_once', () {
    final Random random = seededRandom(1810102);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RunnerAgent> extraLogins = randomStatusWithExtraLogins(random)
          .extraLogins;
      final AgentPlace place = pickOne(random, AgentPlace.values);

      final List<AgentSubscription> listed = listSubscriptionsWithLogin(
        place,
        extraLogins,
      );

      final Set<AgentSubscription> expected = <AgentSubscription>{
        for (final AgentKind agent in listAgentsWithLogin(place))
          AgentSubscription(agent),
        for (final RunnerAgent extra in extraLogins)
          if (extra.place == place &&
              listAgentsWithLogin(place).contains(extra.agent))
            extra.subscription,
      };
      expect(listed.toSet(), expected);
      expect(listed, hasLength(expected.length));
      for (int next = 1; next < listed.length; next += 1) {
        final AgentKind previousAgent = listed[next - 1].agent;
        expect(
          listed[next].agent.index,
          greaterThanOrEqualTo(previousAgent.index),
        );
      }
    }
  });
}
