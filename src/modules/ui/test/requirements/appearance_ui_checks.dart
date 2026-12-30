import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_color_sets.dart';
import '../support/color_contrast.dart';
import '../support/shown_text_colors.dart';
import 'appearance_ui_world.dart';

void expectShownIn(Brightness brightness, {required String place}) {
  final AppColors colors = appColorsFor(brightness);
  final Set<Color> foreignColors = listColorsOnlyIn(oppositeOf(brightness));
  final List<ShownText> shownTexts = readShownTexts();
  final Set<Color> backgrounds = <Color>{
    for (final ShownText shown in shownTexts) shown.background,
  };

  expect(backgrounds, contains(colors.paper), reason: place);
  for (final ShownText shown in shownTexts) {
    final String reason = '"${shown.words}" in $place';
    expect(foreignColors, isNot(contains(shown.color)), reason: reason);
    expect(foreignColors, isNot(contains(shown.background)), reason: reason);
  }
}

void expectReadable(List<ShownText> shownTexts) {
  expect(shownTexts, isNotEmpty);
  for (final ShownText shown in shownTexts) {
    expect(
      measureContrast(shown.color, shown.background),
      greaterThanOrEqualTo(leastTextContrast),
      reason: '"${shown.words}" ${shown.color} on ${shown.background}',
    );
  }
}

Future<void> checkEverySection(
  AppearanceUiWorld world,
  Brightness brightness,
) async {
  world.shownBrightness = brightness;
  for (final AppSection section in AppSection.values) {
    await world.openSection(section);
    expectShownIn(brightness, place: section.label);
  }
}
