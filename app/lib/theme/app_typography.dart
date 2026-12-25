import 'package:flutter/painting.dart';

import 'package:agent_orchestration/theme/app_colors.dart';

abstract final class AppFontFamilies {
  static const String display = 'Optima';
  static const List<String> displayFallback = <String>['Candara', 'Noto Sans'];
  static const String monospace = 'SF Mono';
  static const List<String> monospaceFallback = <String>[
    'Menlo',
    'Consolas',
    'DejaVu Sans Mono',
    'monospace',
  ];
}

abstract final class AppFontSizes {
  static const double caption = 12;
  static const double small = 14;
  static const double body = 16;
  static const double inputBeforeDensity = 52 / 3;
  static const double heading = 20;
  static const double title = 28;
  static const double hero = 40;
}

abstract final class AppDenseFontSizes {
  static const double caption = 12;
  static const double small = 13;
  static const double body = 14;
  static const double heading = 17;
  static const double title = 26;
  static const double hero = 40;
}

abstract final class AppFontWeights {
  static const FontWeight regular = FontWeight.w400;
  static const FontWeight medium = FontWeight.w500;
  static const FontWeight bold = FontWeight.w600;
}

abstract final class AppLineHeights {
  static const double body = 1.5;
  static const double display = 1.1;
  static const double code = 1.6;
  static const double message = 1.75;
}

abstract final class AppTracking {
  static const double codeEm = 0.08;
}

final class AppTextStyles {
  const AppTextStyles({required this.colors});

  final AppColors colors;

  TextStyle get body => TextStyle(
    color: colors.ink,
    fontSize: AppFontSizes.body,
    fontWeight: AppFontWeights.regular,
    height: AppLineHeights.body,
  );

  TextStyle get bodyMedium => TextStyle(
    color: colors.ink,
    fontSize: AppFontSizes.body,
    fontWeight: AppFontWeights.medium,
    height: AppLineHeights.body,
  );

  TextStyle get bodyBold => TextStyle(
    color: colors.ink,
    fontSize: AppFontSizes.body,
    fontWeight: AppFontWeights.bold,
    height: AppLineHeights.body,
  );

  TextStyle get bodyMuted => TextStyle(
    color: colors.inkMuted,
    fontSize: AppFontSizes.body,
    fontWeight: AppFontWeights.regular,
    height: AppLineHeights.body,
  );

  TextStyle get small => TextStyle(
    color: colors.ink,
    fontSize: AppFontSizes.small,
    fontWeight: AppFontWeights.regular,
    height: AppLineHeights.body,
  );

  TextStyle get smallMuted => TextStyle(
    color: colors.inkMuted,
    fontSize: AppFontSizes.small,
    fontWeight: AppFontWeights.regular,
    height: AppLineHeights.body,
  );

  TextStyle get caption => TextStyle(
    color: colors.ink,
    fontSize: AppFontSizes.caption,
    fontWeight: AppFontWeights.regular,
    height: AppLineHeights.body,
  );

  TextStyle get heading => TextStyle(
    color: colors.ink,
    fontSize: AppFontSizes.heading,
    fontWeight: AppFontWeights.bold,
    height: AppLineHeights.display,
  );

  TextStyle get pageTitle => TextStyle(
    color: colors.ink,
    fontFamily: AppFontFamilies.display,
    fontFamilyFallback: AppFontFamilies.displayFallback,
    fontSize: AppFontSizes.title,
    fontWeight: AppFontWeights.bold,
    height: AppLineHeights.display,
  );

  TextStyle get hero => TextStyle(
    color: colors.ink,
    fontFamily: AppFontFamilies.display,
    fontFamilyFallback: AppFontFamilies.displayFallback,
    fontSize: AppFontSizes.hero,
    fontWeight: AppFontWeights.bold,
    height: AppLineHeights.display,
  );

  TextStyle get displayHeading => TextStyle(
    color: colors.ink,
    fontFamily: AppFontFamilies.display,
    fontFamilyFallback: AppFontFamilies.displayFallback,
    fontSize: AppFontSizes.heading,
    fontWeight: AppFontWeights.bold,
    height: AppLineHeights.display,
  );

  static const TextStyle monospace = TextStyle(
    fontFamily: AppFontFamilies.monospace,
    fontFamilyFallback: AppFontFamilies.monospaceFallback,
  );

  TextStyle get code => TextStyle(
    color: colors.ink,
    fontFamily: AppFontFamilies.monospace,
    fontFamilyFallback: AppFontFamilies.monospaceFallback,
    fontSize: AppFontSizes.small,
    height: AppLineHeights.code,
  );
}
