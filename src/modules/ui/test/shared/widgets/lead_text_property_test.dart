import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/lead_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _largestSentenceCount = 12;

void main() {
  testWidgets('test_lead_text_property_never_gets_too_wide_to_read', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88381);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      final String sentence = 'Words ${randomText(random)} ';
      final String text =
          sentence * (1 + random.nextInt(_largestSentenceCount));
      await pumpScrollableAtWidth(tester, width: width, child: LeadText(text));

      final Rect box = tester.getRect(find.text(text));
      expect(box.left, 0);
      expect(box.width, lessThanOrEqualTo(min(width, AppSizes.measure)));
    }
  });
}
