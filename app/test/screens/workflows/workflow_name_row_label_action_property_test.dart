import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/workflows.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';

import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

WorkflowNameRow _buildRowWithAction({
  required TextEditingController controller,
  required Widget labelAction,
}) {
  return WorkflowNameRow(
    controller: controller,
    problem: null,
    onChanged: (String _) {},
    onAgentAdded: () {},
    onPersonStepAdded: () {},
    labelAction: labelAction,
  );
}

void main() {
  test('test_workflow_name_row_constructor_property_keeps_the_label_'
      'action', () {
    final Random random = seededRandom(1220111);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TextEditingController controller = TextEditingController();
      final Widget labelAction = Text(randomText(random));

      final WorkflowNameRow row = _buildRowWithAction(
        controller: controller,
        labelAction: labelAction,
      );

      expect(row.labelAction, same(labelAction));
      controller.dispose();
    }
  });

  testWidgets('test_workflow_name_row_build_row_property_label_action_sits_'
      'on_the_name_label_line', (WidgetTester tester) async {
    final Random random = seededRandom(1220112);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      final String actionText = 'Action ${randomWordPhrase(random)}'.trim();
      final TextEditingController controller = TextEditingController();
      addTearDown(controller.dispose);
      await pumpScrollableOnPlatform(
        tester,
        width: width,
        platform: platformMeantByWidth(width),
        child: _buildRowWithAction(
          controller: controller,
          labelAction: Text(actionText),
        ),
      );

      final FormFieldBlock nameBlock = tester.widget<FormFieldBlock>(
        find.byType(FormFieldBlock),
      );
      final Rect actionRect = tester.getRect(find.text(actionText));
      final Rect fieldRect = tester.getRect(findFieldInput(workflowNameLabel));
      expect(tester.takeException(), isNull, reason: '$width');
      expect(nameBlock.label, workflowNameLabel);
      expect(find.text(actionText), findsOneWidget);
      expect(actionRect.bottom, lessThanOrEqualTo(fieldRect.top));
    }
  });
}
