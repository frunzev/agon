import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_theme.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/theme/page_metrics.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

void main() {
  test('test_for_width_property_breakpoints_at_768_and_1024', () {
    final Random random = seededRandom(2701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final double width = random.nextDouble() * 2000;
      final LayoutSize size = LayoutSize.forWidth(width);

      expect(size.isCompact, width < 768);
      expect(size.isLarge, width >= 1024);
    }
  });

  test('test_page_padding_for_property_grows_with_layout_size', () {
    double previousHorizontal = 0;

    for (final LayoutSize size in LayoutSize.values) {
      final EdgeInsets padding = pagePaddingFor(size);
      expect(padding.left >= previousHorizontal, isTrue);
      previousHorizontal = padding.left;
    }
  });

  test('test_build_app_themes_property_each_one_carries_its_palette', () {
    final Map<ThemeData, AppColors> paletteByTheme = <ThemeData, AppColors>{
      buildLightAppTheme(): lightAppColors,
      buildDarkAppTheme(): darkAppColors,
    };

    paletteByTheme.forEach((ThemeData theme, AppColors colors) {
      expect(theme.extension<AppColors>(), same(colors));
      expect(theme.scaffoldBackgroundColor, colors.paper);
      expect(theme.colorScheme.primary, colors.action);
      expect(theme.hoverColor, colors.pointedFill);
    });
    expect(buildLightAppTheme().brightness, Brightness.light);
    expect(buildDarkAppTheme().brightness, Brightness.dark);
  });
}
