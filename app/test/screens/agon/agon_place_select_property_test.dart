import 'dart:math';

import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/screens/agon/agon_place_select.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

void main() {
  test('test_fit_placement_property_always_a_place_that_fits', () {
    final Random random = seededRandom(1700601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonPlacement chosen = pickOne(random, AgonPlacement.values);
      final LayoutSize layoutSize = LayoutSize.forWidth(
        randomWidth(random, least: narrowestWidth, most: widestWidth),
      );
      final List<AgonPlacement> fitting = listFittingPlacements(layoutSize);

      final AgonPlacement placement = fitPlacement(chosen, layoutSize);

      expect(fitting, contains(placement));
      expect(fitting.contains(AgonPlacement.panel), layoutSize.isLarge);
      if (fitting.contains(chosen)) {
        expect(placement, chosen);
      }
    }
  });
}
