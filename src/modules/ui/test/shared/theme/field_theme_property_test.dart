import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/field_theme.dart';
import 'package:agent_orchestration/shared/theme/ringed_field_border.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_color_sets.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

Set<WidgetState> _randomStates(Random random) {
  return <WidgetState>{
    for (final WidgetState state in WidgetState.values)
      if (random.nextBool()) state,
  };
}

Color? _readRingColor(InputBorder border) {
  return border is RingedFieldBorder ? border.ringColor : null;
}

void main() {
  testWidgets('test_build_field_theme_property_text_starts_at_the_padding', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500804);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      const String hint = 'Paste your key';
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: TextField(
          enabled: random.nextBool(),
          decoration: InputDecoration(
            hintText: hint,
            errorText: random.nextBool() ? 'wrong' : null,
          ),
        ),
      );

      expect(tester.getTopLeft(find.text(hint)).dx, AppSpacing.space3);
    }
  });

  test('test_choose_field_border_property_shows_the_strongest_state', () {
    final Random random = seededRandom(1500801);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppColors colors = appColorsFor(
        pickOne(random, Brightness.values),
      );
      final Set<WidgetState> states = _randomStates(random);

      final InputBorder border = chooseFieldBorder(colors, states);

      final (Color, Color?) expected = switch (states) {
        _ when states.contains(WidgetState.disabled) => (colors.line, null),
        _ when states.contains(WidgetState.error) => (
          colors.danger,
          colors.dangerTint,
        ),
        _ when states.contains(WidgetState.focused) => (
          colors.action,
          colors.actionTint,
        ),
        _ when states.contains(WidgetState.hovered) => (colors.inkMuted, null),
        _ => (colors.fieldLine, null),
      };
      expect(border.borderSide.color, expected.$1, reason: '$states');
      expect(_readRingColor(border), expected.$2, reason: '$states');
      expect(chooseFieldBorder(colors, states), border);
    }
  });

  test('test_build_field_theme_property_disabled_fields_look_sunken', () {
    final Random random = seededRandom(1500802);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppColors colors = appColorsFor(
        pickOne(random, Brightness.values),
      );
      final Set<WidgetState> states = _randomStates(random);
      final Color fill = WidgetStateProperty.resolveAs<Color>(
        buildFieldTheme(colors).fillColor!,
        states,
      );

      expect(
        fill,
        states.contains(WidgetState.disabled)
            ? colors.sunken
            : colors.fieldFill,
      );
    }
  });

  test('test_paint_property_ring_surrounds_the_field', () {
    final Random random = seededRandom(1500803);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppColors colors = appColorsFor(
        pickOne(random, Brightness.values),
      );
      final Rect field = Rect.fromLTWH(
        random.nextDouble() * 100,
        random.nextDouble() * 100,
        50 + random.nextDouble() * 400,
        36,
      );
      final InputBorder border = chooseFieldBorder(colors, const <WidgetState>{
        WidgetState.focused,
      });

      expect(
        (Canvas canvas) => border.paint(canvas, field),
        paints
          ..rrect(
            rrect: RRect.fromRectAndRadius(
              field,
              const Radius.circular(AppRadii.control),
            ).inflate(AppBorders.fieldRing / 2),
            color: colors.actionTint,
          )
          ..rrect(color: colors.action),
      );
    }
  });
}
