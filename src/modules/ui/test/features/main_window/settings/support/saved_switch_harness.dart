import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/form_finders.dart';

Finder findSwitch(String label) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is SwitchToggle && widget.semanticLabel == label,
  );
}

SwitchToggle readSwitch(WidgetTester tester, String label) {
  return tester.widget<SwitchToggle>(findSwitch(label));
}

Future<void> tapSwitch(WidgetTester tester, String label) async {
  await tapVisible(tester, findSwitch(label));
  await pumpFrames(tester);
}
