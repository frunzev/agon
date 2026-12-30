import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/labelled_text_field.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const String _hint = 'Dashes are optional';
const String _problem = 'Remove the last slash';

void main() {
  testWidgets('test_labelled_text_field_property_a_problem_takes_the_place_of_'
      'the_hint', (WidgetTester tester) async {
    final Random random = seededRandom(270381);
    final TextEditingController controller = TextEditingController();
    addTearDown(controller.dispose);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String? problem = i.isEven ? _problem : null;
      await pumpAtRandomWidth(
        tester,
        random,
        child: LabelledTextField(
          label: 'Pairing code',
          hint: _hint,
          controller: controller,
          problem: problem,
          onChanged: (String _) {},
        ),
      );
      await tester.pumpAndSettle();

      final Rect field = tester.getRect(find.byType(TextField));
      final Rect line = tester.getRect(find.text(problem ?? _hint));
      expect(find.text(_hint), findsNWidgets(problem == null ? 1 : 0));
      expect(line.left, field.left);
      expect(line.top - field.bottom, AppSpacing.space2);
    }
  });

  testWidgets('test_labelled_text_field_property_a_problem_marks_the_field', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270382);
    final TextEditingController controller = TextEditingController();
    addTearDown(controller.dispose);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool hasProblem = i.isEven;
      await pumpAtRandomWidth(
        tester,
        random,
        child: LabelledTextField(
          label: 'Pairing code',
          controller: controller,
          problem: hasProblem ? _problem : null,
          onChanged: (String _) {},
        ),
      );
      await tester.pumpAndSettle();

      final BuildContext context = tester.element(find.byType(TextField));
      final InputDecorator decorator = tester.widget(
        find.byType(InputDecorator),
      );
      final bool isMarked =
          decorator.decoration.error != null ||
          decorator.decoration.errorText != null;
      expect(isMarked, hasProblem);
      if (hasProblem) {
        final Text shown = tester.widget<Text>(find.text(_problem));
        expect(shown.style?.color, context.colors.danger);
      }
    }
  });
}
