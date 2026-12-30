import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_activity_line.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const double _gapBelow = 8;
const double _tolerance = 0.5;

void main() {
  testWidgets('test_build_property_a_long_name_stays_on_one_line', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270398);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      final int manyWords = 100 + random.nextInt(100);
      final List<double> heights = <double>[];
      for (final int wordCount in <int>[1, manyWords]) {
        await pumpScrollableAtWidth(
          tester,
          width: width,
          child: AgonActivityLine(activity: 'Clicking ' * wordCount),
        );
        heights.add(tester.getSize(find.byType(AgonActivityLine)).height);
      }

      expect(heights.last, heights.first);
    }
  });

  testWidgets('test_build_property_starts_at_the_edge_with_8_below', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270321);
    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      final String activity = 'Adding step ${random.nextInt(1000)}';
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: AgonActivityLine(activity: activity),
      );

      final Rect line = tester.getRect(find.byType(AgonActivityLine));
      final Rect icon = tester.getRect(find.byType(AppIcon));
      final Rect words = tester.getRect(find.text(activity));
      expect(icon.left, closeTo(line.left, _tolerance));
      expect(icon.width, AppSizes.iconFor(densityMeantByWidth(width)));
      expect(
        line.bottom - max(icon.bottom, words.bottom),
        closeTo(_gapBelow, _tolerance),
      );
    }
  });
}
