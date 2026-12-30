import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:flutter_test/flutter_test.dart';

import 'app_harness.dart';
import 'message_box_menus.dart';

Future<void> showRunStep(WidgetTester tester, String stepName) async {
  await openBoxMenu(
    tester,
    box: find.byType(RunMessageBox),
    menuLabel: stepMenuLabel,
  );
  await tester.tap(findMenuOption(stepName));
  await pumpFrames(tester);
}
