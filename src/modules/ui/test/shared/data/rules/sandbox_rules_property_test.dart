import 'dart:math';

import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

List<PlaceOffer> _randomOffers(Random random) {
  return <PlaceOffer>[
    for (int count = random.nextInt(5); count > 0; count -= 1)
      PlaceOffer(
        place: pickOne(random, AgentPlace.values),
        problem: random.nextBool() ? randomText(random) : null,
      ),
  ];
}

void main() {
  test('test_is_sandbox_off_property_any_way_out_counts_as_off', () {
    final Random random = seededRandom(1812301);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<PlaceOffer> offers = _randomOffers(random);
      final List<PlaceOffer> shuffled = <PlaceOffer>[...offers]
        ..shuffle(random);

      final bool isOff = isSandboxOff(offers);

      expect(
        isOff,
        offers
            .map((PlaceOffer offer) => offer.place)
            .toSet()
            .contains(AgentPlace.localProcess),
      );
      expect(isSandboxOff(shuffled), isOff);
      expect(
        isSandboxOff(<PlaceOffer>[
          ...offers,
          const PlaceOffer(place: AgentPlace.localProcess, problem: null),
        ]),
        isTrue,
      );
    }
    expect(isSandboxOff(null), isFalse);
  });

  test('test_find_sandbox_problem_property_only_the_sandbox_speaks', () {
    final Random random = seededRandom(1812302);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<PlaceOffer> offers = _randomOffers(random);
      final Iterable<PlaceOffer> sandboxes = offers.where(
        (PlaceOffer offer) => offer.place == AgentPlace.container,
      );

      expect(
        findSandboxProblem(offers),
        sandboxes.isEmpty ? null : sandboxes.first.problem,
      );
    }
  });

  test('test_offered_places_property_on_never_leaves_the_sandbox', () {
    expect(sandboxOnlyPlaces, isNot(contains(AgentPlace.localProcess)));
    expect(everyPlace.toSet(), AgentPlace.values.toSet());
  });
}
