import 'dart:math';

import 'package:agent_orchestration/shared/widgets/forms/form_field_block.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const double _edgeTolerance = 0.5;
const String _fieldText = 'field';

FormFieldBlock _buildBlock({
  required String label,
  required Widget? labelAction,
}) {
  return FormFieldBlock(
    label: label,
    labelAction: labelAction,
    children: const <Widget>[Text(_fieldText)],
  );
}

double _randomBlockWidth(Random random) {
  return randomWidth(random, least: narrowestWidth, most: widestWidth);
}

Future<void> _pumpBlock(
  WidgetTester tester, {
  required double width,
  required FormFieldBlock block,
}) {
  return pumpScrollableOnPlatform(
    tester,
    width: width,
    platform: platformMeantByWidth(width),
    child: block,
  );
}

void main() {
  test(
    'test_form_field_block_constructor_property_keeps_the_label_action',
    () {
      final Random random = seededRandom(1530101);

      for (int i = 0; i < propertyIterations; i += 1) {
        final Widget labelAction = Text(randomText(random));
        final String label = randomText(random);

        final FormFieldBlock block = _buildBlock(
          label: label,
          labelAction: labelAction,
        );

        expect(block.labelAction, same(labelAction));
        expect(block.label, label);
      }
    },
  );

  testWidgets('test_form_field_block_build_property_label_action_sits_at_the_'
      'end_of_the_label_line', (WidgetTester tester) async {
    final Random random = seededRandom(1530102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = _randomBlockWidth(random);
      final String label = 'Label ${randomWordPhrase(random)}'.trim();
      final String actionText = 'Action ${randomWordPhrase(random)}'.trim();
      await _pumpBlock(
        tester,
        width: width,
        block: _buildBlock(label: label, labelAction: Text(actionText)),
      );

      final Rect block = tester.getRect(find.byType(FormFieldBlock));
      final Rect labelRect = tester.getRect(find.text(label));
      final Rect actionRect = tester.getRect(find.text(actionText));
      final Rect fieldRect = tester.getRect(find.text(_fieldText));
      expect(tester.takeException(), isNull, reason: '$width');
      expect(actionRect.top, lessThan(labelRect.bottom), reason: '$width');
      expect(actionRect.bottom, lessThanOrEqualTo(fieldRect.top));
      expect(actionRect.left, greaterThanOrEqualTo(labelRect.right));
      expect(
        actionRect.right,
        closeTo(block.right, _edgeTolerance),
        reason: '$width',
      );
    }
  });

  testWidgets('test_form_field_block_build_property_without_a_label_action_'
      'the_field_follows_the_label', (WidgetTester tester) async {
    final Random random = seededRandom(1530103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = _randomBlockWidth(random);
      final String label = 'Label ${randomWordPhrase(random)}'.trim();
      await _pumpBlock(
        tester,
        width: width,
        block: _buildBlock(label: label, labelAction: null),
      );

      final Rect block = tester.getRect(find.byType(FormFieldBlock));
      final Rect labelRect = tester.getRect(find.text(label));
      final Rect fieldRect = tester.getRect(find.text(_fieldText));
      expect(tester.takeException(), isNull, reason: '$width');
      expect(labelRect.left, closeTo(block.left, _edgeTolerance));
      expect(fieldRect.top, greaterThanOrEqualTo(labelRect.bottom));
    }
  });
}
