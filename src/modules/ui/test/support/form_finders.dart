import 'package:agent_orchestration/shared/widgets/forms/form_field_block.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

Finder _findField(String label) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is FormFieldBlock && widget.label == label,
  );
}

Finder findFieldSelect(String label) {
  return find.descendant(
    of: _findField(label),
    matching: find.byType(TextButton),
  );
}

Finder findFieldInput(String label) {
  return find.descendant(
    of: _findField(label),
    matching: find.byType(TextField),
  );
}

Finder findFieldText(String label, String text) {
  return find.descendant(of: _findField(label), matching: find.text(text));
}

Future<void> enterFieldText(
  WidgetTester tester, {
  required String label,
  required String text,
}) async {
  final Finder input = findFieldInput(label);

  await tester.ensureVisible(input);
  await tester.enterText(input, text);
  await tester.pump();
}

Future<void> addFieldTag(
  WidgetTester tester, {
  required String label,
  required String tag,
}) async {
  await enterFieldText(tester, label: label, text: tag);
  await tester.testTextInput.receiveAction(TextInputAction.done);
  await tester.pump();
}

Future<void> tapVisible(WidgetTester tester, Finder target) async {
  await tester.ensureVisible(target);
  await tester.pump();
  await tester.tap(target);
}
