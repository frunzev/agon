import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_theme.dart';
import 'package:agent_orchestration/theme/app_typography.dart';

import '../support/random_inputs.dart';

Set<WidgetState> _randomStates(Random random) {
  return <WidgetState>{
    for (final WidgetState state in WidgetState.values)
      if (random.nextBool()) state,
  };
}

void _expectRaisedPanelBorder(ShapeBorder? shape) {
  expect(shape, isA<RoundedRectangleBorder>());
  final RoundedRectangleBorder panel = shape! as RoundedRectangleBorder;
  expect(panel.side.color, AppColors.lineStrong);
  expect(panel.side.width, AppBorders.thin);
  expect(
    panel.borderRadius,
    const BorderRadius.all(Radius.circular(AppRadii.control)),
  );
}

void main() {
  test('test_build_app_theme_property_menus_sit_on_a_flat_raised_panel', () {
    final PopupMenuThemeData menus = buildAppTheme().popupMenuTheme;

    expect(menus.color, AppColors.raised);
    expect(menus.elevation, 0);
    expect(menus.surfaceTintColor, AppColors.transparent);
    expect(menus.menuPadding, const EdgeInsets.all(AppSpacing.space1));
    _expectRaisedPanelBorder(menus.shape);
  });

  test('test_build_app_theme_property_menu_labels_use_small_text_in_any_'
      'state', () {
    final Random random = seededRandom(98201);
    final WidgetStateProperty<TextStyle?>? labels =
        buildAppTheme().popupMenuTheme.labelTextStyle;

    for (int i = 0; i < propertyIterations; i += 1) {
      expect(labels?.resolve(_randomStates(random)), AppTextStyles.small);
    }
  });

  test('test_build_app_theme_property_tooltips_share_the_menu_panel', () {
    final TooltipThemeData tooltips = buildAppTheme().tooltipTheme;
    final Decoration? decoration = tooltips.decoration;

    expect(decoration, isA<ShapeDecoration>());
    final ShapeDecoration panel = decoration! as ShapeDecoration;
    expect(panel.color, AppColors.raised);
    _expectRaisedPanelBorder(panel.shape);
    expect(tooltips.textStyle, AppTextStyles.small);
  });
}
