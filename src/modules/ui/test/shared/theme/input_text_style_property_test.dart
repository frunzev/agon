import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/input_text_style.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const Key _probeKey = Key('probe');

void main() {
  testWidgets('test_build_input_text_style_property_changes_only_the_size', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88351);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final TargetPlatform platform = pickOne(random, TargetPlatform.values);
      await tester.pumpWidget(
        wrapInApp(const SizedBox(key: _probeKey), platform: platform),
      );
      final BuildContext context = tester.element(find.byKey(_probeKey));

      final TextStyle style = buildInputTextStyle(context);

      final bool isTouch = LayoutDensity.forPlatform(platform).isTouch;
      final double fontSize = isTouch
          ? AppFontSizes.body
          : AppFontSizes.inputBeforeDensity;
      expect(style, context.textStyles.body.copyWith(fontSize: fontSize));
    }
  });
}
