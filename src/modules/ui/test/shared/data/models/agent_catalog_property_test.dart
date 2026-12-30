import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/agent_catalog_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_agent_choice_json.dart';

void main() {
  test('test_find_offer_property_finds_the_first_offer_of_the_agent', () {
    final Random random = seededRandom(91011);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentCatalog catalog = decodeAgentCatalog(
        randomAgentCatalogJson(random),
      );
      final AgentKind agent = pickOne(random, AgentKind.values);
      final Iterable<AgentOffer> offers = catalog.offers.where(
        (AgentOffer offer) => offer.agent == agent,
      );

      expect(catalog.findOffer(agent), same(offers.firstOrNull));
    }
  });
}
