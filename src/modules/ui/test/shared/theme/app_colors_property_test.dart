import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_color_sets.dart';
import '../../support/color_contrast.dart';
import '../../support/random_inputs.dart';

typedef _TextPair = ({Color text, Color background});

List<_TextPair> _listTextPairs(AppColors colors) {
  final List<Color> pageBackgrounds = <Color>[
    colors.ground,
    colors.paper,
    colors.raised,
    colors.sunken,
    colors.fieldFill,
    colors.filterFill,
    colors.softFill,
    colors.softFillHovered,
  ];
  final List<Color> tints = <Color>[
    colors.actionTint,
    colors.attentionTint,
    colors.dangerTint,
    colors.addedTint,
  ];
  final List<Color> accents = <Color>[
    colors.action,
    colors.attention,
    colors.danger,
    colors.codeKeyword,
    colors.codeString,
    colors.codeFunction,
    colors.codeNumber,
  ];

  return <_TextPair>[
    for (final Color background in <Color>[...pageBackgrounds, ...tints])
      for (final Color text in <Color>[colors.ink, colors.inkMuted])
        (text: text, background: background),
    for (final Color background in pageBackgrounds)
      for (final Color text in accents) (text: text, background: background),
    (text: colors.attention, background: colors.attentionTint),
    (text: colors.danger, background: colors.dangerTint),
    (text: colors.onFill, background: colors.actionFill),
    (text: colors.onFill, background: colors.dangerFill),
    (text: colors.paper, background: colors.attention),
  ];
}

void main() {
  test('test_app_palettes_property_text_stands_out_from_its_background', () {
    for (final Brightness brightness in Brightness.values) {
      for (final _TextPair pair in _listTextPairs(appColorsFor(brightness))) {
        expect(
          measureContrast(pair.text, pair.background),
          greaterThanOrEqualTo(leastTextContrast),
          reason: '$brightness ${pair.text} on ${pair.background}',
        );
      }
    }
  });

  test('test_app_colors_lerp_property_is_always_one_whole_palette', () {
    final Random random = seededRandom(1500201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final double progress = random.nextDouble();
      final AppColors shown = lightAppColors.lerp(darkAppColors, progress);

      expect(shown, same(progress < 0.5 ? lightAppColors : darkAppColors));
      expect(lightAppColors.lerp(null, progress), same(lightAppColors));
    }
  });

  test('test_app_colors_copy_with_property_keeps_the_palette', () {
    for (final Brightness brightness in Brightness.values) {
      final AppColors colors = appColorsFor(brightness);
      expect(colors.copyWith(), same(colors));
    }
  });
}
