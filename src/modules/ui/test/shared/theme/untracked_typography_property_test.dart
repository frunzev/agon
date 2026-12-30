import 'package:agent_orchestration/shared/theme/app_theme.dart';
import 'package:agent_orchestration/shared/theme/untracked_typography.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

List<TextStyle?> _listStyles(TextTheme styles) {
  return <TextStyle?>[
    styles.displayLarge,
    styles.displayMedium,
    styles.displaySmall,
    styles.headlineLarge,
    styles.headlineMedium,
    styles.headlineSmall,
    styles.titleLarge,
    styles.titleMedium,
    styles.titleSmall,
    styles.bodyLarge,
    styles.bodyMedium,
    styles.bodySmall,
    styles.labelLarge,
    styles.labelMedium,
    styles.labelSmall,
  ];
}

void _expectNoTracking(TextTheme styles) {
  for (final TextStyle? style in _listStyles(styles)) {
    expect(style!.letterSpacing ?? 0, 0);
  }
}

void main() {
  test('test_build_untracked_typography_property_no_style_is_spaced', () {
    for (final TargetPlatform platform in TargetPlatform.values) {
      final Typography typography = buildUntrackedTypography(
        platform: platform,
        colorScheme: const ColorScheme.light(),
      );

      for (final ScriptCategory script in ScriptCategory.values) {
        _expectNoTracking(typography.geometryThemeFor(script));
      }
    }
  });

  test('test_build_app_theme_property_shown_text_is_not_spaced', () {
    for (final ThemeData theme in <ThemeData>[
      buildLightAppTheme(),
      buildDarkAppTheme(),
    ]) {
      for (final ScriptCategory script in ScriptCategory.values) {
        final ThemeData shown = ThemeData.localize(
          theme,
          theme.typography.geometryThemeFor(script),
        );
        _expectNoTracking(shown.textTheme);
        _expectNoTracking(shown.primaryTextTheme);
      }
    }
  });
}
