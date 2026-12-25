import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'form_finders.dart';
import 'message_box_menus.dart';

Future<void> chooseInField(
  WidgetTester tester, {
  required String label,
  required String optionLabel,
}) async {
  await tapVisible(tester, findFieldSelect(label));
  await pumpFrames(tester);
  await chooseMenuOption(tester, optionLabel);
}
