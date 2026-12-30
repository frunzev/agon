import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/field_theme.dart';
import 'package:agent_orchestration/shared/theme/untracked_typography.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

ThemeData buildLightAppTheme() {
  return _buildAppTheme(colors: lightAppColors, brightness: Brightness.light);
}

ThemeData buildDarkAppTheme() {
  return _buildAppTheme(colors: darkAppColors, brightness: Brightness.dark);
}

ThemeData _buildAppTheme({
  required AppColors colors,
  required Brightness brightness,
}) {
  final AppTextStyles textStyles = AppTextStyles(colors: colors);
  final ColorScheme colorScheme = _buildColorScheme(
    colors: colors,
    brightness: brightness,
  );

  return ThemeData(
    brightness: brightness,
    extensions: <ThemeExtension<AppColors>>[colors],
    visualDensity: VisualDensity.standard,
    colorScheme: colorScheme,
    scaffoldBackgroundColor: colors.paper,
    canvasColor: colors.paper,
    splashFactory: NoSplash.splashFactory,
    highlightColor: AppColors.transparent,
    hoverColor: colors.pointedFill,
    focusColor: colors.actionTint,
    dividerColor: colors.line,
    typography: buildUntrackedTypography(
      platform: defaultTargetPlatform,
      colorScheme: colorScheme,
    ),
    textTheme: TextTheme(
      bodyLarge: textStyles.body,
      bodyMedium: textStyles.body,
      bodySmall: textStyles.small,
      titleMedium: textStyles.body,
    ),
    inputDecorationTheme: buildFieldTheme(colors),
    textSelectionTheme: TextSelectionThemeData(
      cursorColor: colors.action,
      selectionColor: colors.actionTint,
    ),
    popupMenuTheme: PopupMenuThemeData(
      color: colors.raised,
      surfaceTintColor: AppColors.transparent,
      elevation: 0,
      shape: _buildRaisedShape(colors: colors, radius: AppRadii.panel),
      menuPadding: const EdgeInsets.all(AppSpacing.space2),
      labelTextStyle: WidgetStatePropertyAll<TextStyle>(textStyles.body),
    ),
    tooltipTheme: _buildTooltipTheme(colors: colors, textStyles: textStyles),
  );
}

ColorScheme _buildColorScheme({
  required AppColors colors,
  required Brightness brightness,
}) {
  return ColorScheme(
    brightness: brightness,
    primary: colors.action,
    onPrimary: colors.onFill,
    secondary: colors.action,
    onSecondary: colors.onFill,
    error: colors.danger,
    onError: colors.onFill,
    surface: colors.paper,
    onSurface: colors.ink,
    outline: colors.lineStrong,
    outlineVariant: colors.line,
  );
}

RoundedRectangleBorder _buildRaisedShape({
  required AppColors colors,
  required double radius,
}) {
  return RoundedRectangleBorder(
    borderRadius: BorderRadius.circular(radius),
    side: BorderSide(color: colors.lineStrong),
  );
}

TooltipThemeData _buildTooltipTheme({
  required AppColors colors,
  required AppTextStyles textStyles,
}) {
  return TooltipThemeData(
    decoration: ShapeDecoration(
      color: colors.raised,
      shape: _buildRaisedShape(colors: colors, radius: AppRadii.control),
    ),
    textStyle: textStyles.small,
    padding: const EdgeInsets.symmetric(
      horizontal: AppSpacing.space2,
      vertical: AppSpacing.space1,
    ),
  );
}
