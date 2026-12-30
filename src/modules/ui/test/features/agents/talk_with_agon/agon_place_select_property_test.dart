import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_place_select.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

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
      expect(
        placement,
        fitting.contains(chosen) ? chosen : AgonPlacement.popup,
      );
    }
  });

  test('test_list_fitting_placements_property_popup_then_right', () {
    final Random random = seededRandom(1700602);

    for (int i = 0; i < propertyIterations; i += 1) {
      final LayoutSize layoutSize = LayoutSize.forWidth(
        randomWidth(random, least: narrowestWidth, most: widestWidth),
      );

      final List<String> labels = <String>[
        for (final AgonPlacement placement in listFittingPlacements(
          layoutSize,
        ))
          placement.label,
      ];

      expect(labels, <String>['Popup', if (layoutSize.isLarge) 'Right']);
    }
  });
}
