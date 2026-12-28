import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'random_inputs.dart';
import 'widget_harness.dart';

const int _mostTextFields = 5;

Widget _buildTextFields(int fieldCount) {
  final List<Widget> fields = <Widget>[];
  for (int i = 0; i < fieldCount; i += 1) {
    fields.add(const TextField());
  }
  return Column(children: fields);
}

void main() {
  testWidgets('test_testExecutable_property_every_text_field_is_answered', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(310087);
    final TestDefaultBinaryMessenger messenger =
        tester.binding.defaultBinaryMessenger;
    final int earlierQuestionCount = messenger.pendingMessageCount;

    for (final TargetPlatform platform in TargetPlatform.values) {
      final int fieldCount = 1 + random.nextInt(_mostTextFields);
      final Widget fields = _buildTextFields(fieldCount);

      await tester.pumpWidget(wrapInApp(fields, platform: platform));
      await tester.pumpAndSettle();

      expect(
        messenger.pendingMessageCount,
        lessThanOrEqualTo(earlierQuestionCount),
        reason: platform.name,
      );
    }
  });
}
