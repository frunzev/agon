import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/widgets/app_button.dart';

List<VoidCallback?> readAppButtonCallbacks(WidgetTester tester) {
  return <VoidCallback?>[
    for (final AppButton button in tester.widgetList<AppButton>(
      find.byType(AppButton),
    ))
      button.onPressed,
  ];
}

Future<void> expectButtonsWaitForHeldSave(
  WidgetTester tester,
  Completer<void> heldSave,
) async {
  final List<VoidCallback?> whileSaving = readAppButtonCallbacks(tester);
  heldSave.complete();
  await tester.pump();

  expect(whileSaving, everyElement(isNull));
  expect(readAppButtonCallbacks(tester), everyElement(isNotNull));
}

Future<void> doubleTapSaveWhileHeld(
  WidgetTester tester, {
  required Finder saveButton,
  required Completer<void> heldSave,
}) async {
  await tester.ensureVisible(saveButton);
  await tester.pump();

  await tester.tap(saveButton);
  await tester.tap(saveButton);
  heldSave.complete();
  await tester.pump();
}
