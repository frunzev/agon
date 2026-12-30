import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/hostile_texts.dart';
import '../../../bridge/support/random_catalog_json.dart';

const int _largestListLength = 7;

node.PlaceOffer _randomNodeOffer(Random random) {
  if (random.nextBool()) {
    return node.PlaceOffer.fromJson(randomPlaceOfferJson(random));
  }
  return node.PlaceOffer(
    place: pickOne(random, node.AgentPlace.values),
    problem: random.nextBool() ? null : randomHostileText(random),
  );
}

List<node.PlaceOffer> _randomNodeOffers(Random random) {
  final int count = random.nextInt(_largestListLength);
  return <node.PlaceOffer>[
    for (int i = 0; i < count; i += 1) _randomNodeOffer(random),
  ];
}

void main() {
  test('test_map_place_offers_from_node_property_keeps_every_offer', () {
    final Random random = seededRandom(71306);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<node.PlaceOffer> wireOffers = _randomNodeOffers(random);

      final List<PlaceOffer> offers = mapPlaceOffersFromNode(wireOffers);

      expect(offers, <PlaceOffer>[
        for (final node.PlaceOffer offer in wireOffers)
          PlaceOffer(place: offer.place, problem: offer.problem),
      ]);
    }
  });

  test(
    'test_map_place_offers_from_node_property_problem_text_is_untouched',
    () {
      final Random random = seededRandom(71307);
      for (int i = 0; i < propertyIterations; i += 1) {
        final List<node.PlaceOffer> wireOffers = _randomNodeOffers(random);

        final List<PlaceOffer> offers = mapPlaceOffersFromNode(wireOffers);

        expect(offers.length, wireOffers.length);
        for (int j = 0; j < offers.length; j += 1) {
          final String? wireProblem = wireOffers[j].problem;
          expect(offers[j].problem, wireProblem);
          expect(offers[j].problem == null, wireProblem == null);
        }
      }
    },
  );

  test('test_map_place_offers_from_node_property_result_stays_fixed', () {
    final Random random = seededRandom(71308);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<node.PlaceOffer> wireOffers = _randomNodeOffers(random);
      final List<PlaceOffer> offers = mapPlaceOffersFromNode(wireOffers);
      final List<PlaceOffer> offersAtMapping = List<PlaceOffer>.of(offers);
      const PlaceOffer extraOffer = PlaceOffer(
        place: AgentPlace.container,
        problem: null,
      );

      wireOffers.insert(0, _randomNodeOffer(random));

      expect(offers, offersAtMapping);
      expect(() => offers.add(extraOffer), throwsUnsupportedError);
    }
  });
}
