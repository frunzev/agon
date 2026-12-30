import 'dart:math';

import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/fakes.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const String _skillsNote =
    'Agents use automatic skills on their own when the work fits. Other '
    'skills run only when a task, job or workflow agent picks them.';

Future<double> _pumpAppAtRandomWidth(
  WidgetTester tester, {
  required Random random,
  required AppRoute route,
}) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  await pumpApp(
    tester,
    size: Size(width, desktopHeight),
    route: route,
    dependencies: buildGalleryDependencies(),
  );
  return width;
}

void _expectBodySizedMutedText(WidgetTester tester, String text) {
  final TextStyle? style = tester.widget<Text>(find.text(text)).style;

  expect(style?.fontSize, AppFontSizes.body, reason: text);
  expect(style?.color, darkAppColors.inkMuted, reason: text);
}

void main() {
  testWidgets('test_skills_screen_property_note_is_body_sized_at_any_width', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9501);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _pumpAppAtRandomWidth(
        tester,
        random: random,
        route: const SectionRoute(AppSection.skills),
      );

      _expectBodySizedMutedText(tester, _skillsNote);
    }
  });
}
