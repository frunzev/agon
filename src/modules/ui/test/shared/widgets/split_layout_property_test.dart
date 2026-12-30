import 'dart:math';

import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/split_layout.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const double _widestNarrowWindow = LayoutSize.largeMinimumWidth - 1;

Finder _findBoxOfHeight(double height) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is SizedBox && widget.height == height,
  );
}

void main() {
  testWidgets('test_split_layout_property_children_keep_state_when_resized', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116002);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double wide = randomWidth(
        random,
        least: LayoutSize.largeMinimumWidth,
        most: widestWidth,
      );
      final double narrow = randomWidth(
        random,
        least: LayoutSize.mediumMinimumWidth,
        most: _widestNarrowWindow,
      );
      final bool startsWide = random.nextBool();
      final String typed = 'typed $i ${randomWordPhrase(random)}';
      final Widget layout = SplitLayout(
        proportion: pickOne(random, SplitProportion.values),
        start: const TextField(),
        end: const Text('end'),
      );
      await tester.pumpWidget(const SizedBox());
      await pumpScrollableAtWidth(
        tester,
        width: startsWide ? wide : narrow,
        child: layout,
      );
      await tester.enterText(find.byType(TextField), typed);

      await pumpScrollableAtWidth(
        tester,
        width: startsWide ? narrow : wide,
        child: layout,
      );

      final EditableText field = tester.widget<EditableText>(
        find.byType(EditableText),
      );
      expect(field.controller.text, typed);
      expect(find.text('end'), findsOneWidget);
    }
  });

  testWidgets('test_split_layout_property_wide_widths_follow_proportion', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116003);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final SplitProportion proportion = pickOne(
        random,
        SplitProportion.values,
      );
      final double width = randomWidth(
        random,
        least: LayoutSize.largeMinimumWidth,
        most: widestWidth,
      );
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: SplitLayout(
          proportion: proportion,
          start: const SizedBox(height: 10),
          end: const SizedBox(height: 20),
        ),
      );

      final double startWidth = tester.getSize(_findBoxOfHeight(10)).width;
      final double endWidth = tester.getSize(_findBoxOfHeight(20)).width;
      final double expectedRatio = proportion.startFlex / proportion.endFlex;
      expect(startWidth / endWidth, closeTo(expectedRatio, 0.01));
    }
  });
}
