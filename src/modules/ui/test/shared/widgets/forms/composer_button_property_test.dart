import 'dart:math';

import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/widgets/forms/composer_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

void main() {
  testWidgets('test_composer_button_property_is_round_named_and_pressable', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1700301);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ComposerButtonKind kind = pickOne(
        random,
        ComposerButtonKind.values,
      );
      int presses = 0;
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: Center(
          child: ComposerButton(kind: kind, onPressed: () => presses += 1),
        ),
      );

      await tester.tap(find.byTooltip(kind.label));

      final Size size = tester.getSize(find.byType(TextButton));
      final bool showsStop = kind == ComposerButtonKind.stop;
      expect(presses, 1);
      expect(size.width, size.height);
      expect(find.byType(AppIcon), showsStop ? findsNothing : findsOneWidget);
    }
  });
}
