import 'dart:async';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

Future<void> finishSaveAfterRemovingForm(
  WidgetTester tester,
  Completer<void> pendingSave,
) async {
  await tester.pumpWidget(const SizedBox.shrink());
  pendingSave.complete();
  await tester.pump();

  expect(tester.takeException(), isNull);
}
