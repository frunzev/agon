import 'package:flutter/material.dart';

import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/field_padding.dart';
import 'package:agent_orchestration/theme/layout_density.dart';

ThemeData buildAppTheme() {
  const ColorScheme colorScheme = ColorScheme.dark(
    primary: AppColors.action,
    onPrimary: AppColors.paper,
    secondary: AppColors.action,
    error: AppColors.danger,
    surface: AppColors.paper,
    onSurface: AppColors.ink,
    outline: AppColors.lineStrong,
    outlineVariant: AppColors.line,
  );

  const BorderRadius controlRadius = BorderRadius.all(
    Radius.circular(AppRadii.control),
  );
  const RoundedRectangleBorder raisedPanelShape = RoundedRectangleBorder(
    borderRadius: controlRadius,
    side: BorderSide(color: AppColors.lineStrong),
  );

  final InputDecorationThemeData inputDecorationTheme =
      InputDecorationThemeData(
        filled: true,
        fillColor: AppColors.raised,
        isDense: true,
        contentPadding: singleLineFieldPaddingFor(LayoutDensity.touch),
        hintStyle: const TextStyle(color: AppColors.inkMuted),
        border: const OutlineInputBorder(
          borderRadius: controlRadius,
          borderSide: BorderSide(color: AppColors.lineStrong),
        ),
        enabledBorder: const OutlineInputBorder(
          borderRadius: controlRadius,
          borderSide: BorderSide(color: AppColors.lineStrong),
        ),
        focusedBorder: const OutlineInputBorder(
          borderRadius: controlRadius,
          borderSide: BorderSide(
            color: AppColors.action,
            width: AppBorders.selected,
          ),
        ),
        errorBorder: const OutlineInputBorder(
          borderRadius: controlRadius,
          borderSide: BorderSide(color: AppColors.danger),
        ),
      );

  return ThemeData(
    brightness: Brightness.dark,
    visualDensity: VisualDensity.standard,
    colorScheme: colorScheme,
    scaffoldBackgroundColor: AppColors.paper,
    canvasColor: AppColors.paper,
    splashFactory: NoSplash.splashFactory,
    highlightColor: AppColors.transparent,
    hoverColor: AppColors.sunken,
    focusColor: AppColors.actionTint,
    dividerColor: AppColors.line,
    textTheme: const TextTheme(
      bodyLarge: AppTextStyles.body,
      bodyMedium: AppTextStyles.body,
      bodySmall: AppTextStyles.small,
      titleMedium: AppTextStyles.body,
    ),
    inputDecorationTheme: inputDecorationTheme,
    textSelectionTheme: const TextSelectionThemeData(
      cursorColor: AppColors.action,
    ),
    popupMenuTheme: const PopupMenuThemeData(
      color: AppColors.raised,
      surfaceTintColor: AppColors.transparent,
      elevation: 0,
      shape: raisedPanelShape,
      menuPadding: EdgeInsets.all(AppSpacing.space1),
      labelTextStyle: WidgetStatePropertyAll<TextStyle>(AppTextStyles.small),
    ),
    tooltipTheme: const TooltipThemeData(
      decoration: ShapeDecoration(
        color: AppColors.raised,
        shape: raisedPanelShape,
      ),
      textStyle: AppTextStyles.small,
      padding: EdgeInsets.symmetric(
        horizontal: AppSpacing.space2,
        vertical: AppSpacing.space1,
      ),
    ),
  );
}
