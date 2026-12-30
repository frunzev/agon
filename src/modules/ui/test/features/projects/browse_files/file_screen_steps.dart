import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';

Finder findPicker(String label) {
  return find.byWidgetPredicate(
    (Widget widget) =>
        widget is SelectField<String> && widget.menuLabel == label,
  );
}

Future<void> choosePickerOption(
  WidgetTester tester, {
  required String label,
  required String option,
}) async {
  await tester.ensureVisible(findPicker(label));
  await tester.pump();
  await tester.tap(findPicker(label));
  await pumpFrames(tester);
  await tester.tap(find.text(option).last);
  await pumpFrames(tester);
}
