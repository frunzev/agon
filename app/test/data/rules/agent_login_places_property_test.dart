import 'dart:math';

import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/agent_login_places.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/runner_pages.dart';

void main() {
  test('test_list_agents_with_login_property_docker_knows_only_claude', () {
    for (final AgentPlace place in AgentPlace.values) {
      for (final AgentKind agent in AgentKind.values) {
        final bool canLogIn =
            place == AgentPlace.localProcess || agent == AgentKind.claudeCode;

        expect(listAgentsWithLogin(place).contains(agent), canLogIn);
      }
    }
  });

  test('test_find_login_place_property_is_offered_and_knows_the_agent', () {
    final Random random = seededRandom(1810101);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<PlaceOffer> offers = randomPlaceOffers(random);
      final AgentKind agent = pickOne(random, AgentKind.values);
      final Set<AgentPlace> possible = <AgentPlace>{
        for (final AgentPlace place in findOfferedPlaces(offers))
          if (listAgentsWithLogin(place).contains(agent)) place,
      };

      final AgentPlace? place = findLoginPlace(agent, offers);

      if (possible.isEmpty) {
        expect(place, isNull);
      } else {
        expect(possible, contains(place));
      }
    }
  });
}
