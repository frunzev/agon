import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_theme.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/light_look.dart';
import '../../support/random_inputs.dart';

Set<WidgetState> _randomStates(Random random) {
  return <WidgetState>{
    for (final WidgetState state in WidgetState.values)
      if (random.nextBool()) state,
  };
}

void _expectRaisedPanelBorder(ShapeBorder? shape, {required double radius}) {
  expect(shape, isA<RoundedRectangleBorder>());
  final RoundedRectangleBorder panel = shape! as RoundedRectangleBorder;
  expect(panel.side.color, lightAppColors.lineStrong);
  expect(panel.side.width, AppBorders.thin);
  expect(panel.borderRadius, BorderRadius.circular(radius));
}

void main() {
  test('test_build_app_theme_property_menus_sit_on_a_flat_raised_panel', () {
    final PopupMenuThemeData menus = buildLightAppTheme().popupMenuTheme;

    expect(menus.color, lightAppColors.raised);
    expect(menus.elevation, 0);
    expect(menus.surfaceTintColor, AppColors.transparent);
    expect(menus.menuPadding, const EdgeInsets.all(AppSpacing.space2));
    _expectRaisedPanelBorder(menus.shape, radius: AppRadii.panel);
  });

  test('test_build_app_theme_property_menu_labels_use_body_text_in_any_'
      'state', () {
    final Random random = seededRandom(98201);
    final WidgetStateProperty<TextStyle?>? labels =
        buildLightAppTheme().popupMenuTheme.labelTextStyle;

    for (int i = 0; i < propertyIterations; i += 1) {
      expect(labels?.resolve(_randomStates(random)), lightTextStyles.body);
    }
  });

  test('test_build_app_theme_property_tooltips_share_the_menu_panel', () {
    final TooltipThemeData tooltips = buildLightAppTheme().tooltipTheme;
    final Decoration? decoration = tooltips.decoration;

    expect(decoration, isA<ShapeDecoration>());
    final ShapeDecoration panel = decoration! as ShapeDecoration;
    expect(panel.color, lightAppColors.raised);
    _expectRaisedPanelBorder(panel.shape, radius: AppRadii.control);
    expect(tooltips.textStyle, lightTextStyles.small);
  });
}
