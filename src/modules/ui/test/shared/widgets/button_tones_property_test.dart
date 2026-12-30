import 'dart:math';

import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_palettes.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_button_style.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_color_sets.dart';
import '../../support/color_contrast.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

Widget _buildButton(ButtonTone tone, VoidCallback? onPressed) {
  const String label = 'Approve';
  return switch (tone) {
    ButtonTone.secondary => AppButton.secondary(
      label: label,
      onPressed: onPressed,
    ),
    ButtonTone.primary => AppButton.primary(
      label: label,
      onPressed: onPressed,
    ),
    ButtonTone.danger => AppButton.danger(label: label, onPressed: onPressed),
    ButtonTone.pressed => AppIconButton.pressed(
      label: label,
      icon: AppIconKind.pin,
      onPressed: onPressed,
    ),
    ButtonTone.quiet => AppButton.quiet(label: label, onPressed: onPressed),
  };
}

void main() {
  test('test_text_in_property_stays_readable_on_the_button_fill', () {
    for (final Brightness brightness in Brightness.values) {
      final AppColors colors = appColorsFor(brightness);
      for (final ButtonTone tone in ButtonTone.values) {
        final Color fill = Color.alphaBlend(tone.fillIn(colors), colors.paper);
        final Color hoverFill = tone.hoverFillIn(colors);

        expect(
          measureContrast(tone.textIn(colors), fill),
          greaterThanOrEqualTo(leastTextContrast),
          reason: '$brightness $tone',
        );
        expect(
          measureContrast(tone.hoverTextIn(colors), hoverFill),
          greaterThanOrEqualTo(leastTextContrast),
          reason: '$brightness $tone hovered',
        );
      }
    }
  });

  testWidgets('test_app_button_property_fill_follows_tone_and_state', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500301);

    for (final ButtonTone tone in ButtonTone.values) {
      final bool isEnabled = random.nextBool();
      final Widget button = _buildButton(tone, isEnabled ? () {} : null);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: button,
      );
      await tester.pumpAndSettle();

      final Material surface = tester.widget<Material>(
        find.descendant(
          of: find.byWidget(button),
          matching: find.byType(Material),
        ),
      );
      final Color expectedFill = isEnabled
          ? tone.fillIn(lightAppColors)
          : tone.disabledFillIn(lightAppColors);
      final OutlinedBorder shape = surface.shape! as OutlinedBorder;
      expect(surface.color, expectedFill, reason: '$tone $isEnabled');
      final BorderSide expectedSide = tone == ButtonTone.pressed
          ? BorderSide(color: lightAppColors.action)
          : BorderSide.none;
      expect(shape.side, expectedSide, reason: '$tone $isEnabled');
    }
  });

  testWidgets('test_app_icon_button_property_is_a_named_square', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500302);
    final SemanticsHandle semantics = tester.ensureSemantics();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      final String label = 'Open ${randomWordPhrase(random)}'.trim();
      final AppIconKind icon = pickOne(random, AppIconKind.values);
      int pressCount = 0;
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: Center(
          child: random.nextBool()
              ? AppIconButton.quiet(
                  label: label,
                  icon: icon,
                  onPressed: () => pressCount += 1,
                )
              : AppIconButton.roundQuiet(
                  label: label,
                  icon: icon,
                  onPressed: () => pressCount += 1,
                ),
        ),
      );

      final double extent = AppSizes.controlHeightFor(
        densityMeantByWidth(width),
      );
      final Finder button = find.byType(TextButton);
      await tester.tap(button);
      await tester.pump();

      expect(tester.getSize(button), Size.square(extent), reason: '$width');
      expect(find.byTooltip(label), findsOneWidget);
      expect(find.bySemanticsLabel(label), findsOneWidget);
      expect(pressCount, 1);
    }
    semantics.dispose();
  });
}
