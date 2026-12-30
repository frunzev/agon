import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/widgets/effort_bars.dart';
import 'package:agent_orchestration/shared/widgets/monogram.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const double _monogramExtent = 18;

List<Color?> _readBarColors(WidgetTester tester) {
  final Iterable<DecoratedBox> bars = tester.widgetList<DecoratedBox>(
    find.descendant(
      of: find.byType(EffortBars),
      matching: find.byType(DecoratedBox),
    ),
  );
  return <Color?>[
    for (final DecoratedBox bar in bars)
      (bar.decoration as BoxDecoration).color,
  ];
}

void main() {
  test('test_effort_bars_constructor_property_refuses_impossible_levels', () {
    final Random random = seededRandom(1500401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int filledCount = random.nextInt(20) - 10;
      final bool isPossible =
          filledCount >= 0 && filledCount <= effortBarCount;

      if (isPossible) {
        expect(EffortBars(filledCount: filledCount).filledCount, filledCount);
      } else {
        expect(
          () => EffortBars(filledCount: filledCount),
          throwsArgumentError,
        );
      }
    }
  });

  testWidgets('test_effort_bars_property_fills_the_first_bars_only', (
    WidgetTester tester,
  ) async {
    for (int filled = 0; filled <= effortBarCount; filled += 1) {
      await pumpScrollableAtWidth(
        tester,
        width: desktopWidth,
        child: EffortBars(filledCount: filled),
      );

      expect(_readBarColors(tester), <Color>[
        for (int position = 0; position < effortBarCount; position += 1)
          if (position < filled)
            lightAppColors.action
          else
            lightAppColors.lineStrong,
      ]);
    }
  });

  testWidgets('test_monogram_property_keeps_one_square_size', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String letters = pickOne(random, <String>['C', 'O', 'G', 'AI']);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: Center(child: Monogram(letters)),
      );

      expect(
        tester.getSize(find.byType(Monogram)),
        const Size.square(_monogramExtent),
      );
      expect(find.text(letters), findsOneWidget);
    }
  });
}
