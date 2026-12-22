import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

import '../support/app_harness.dart';
import '../support/builder_harness.dart';
import '../support/form_finders.dart';

const String _labelWordSeparator = ' ';
const String _nameWordSeparator = '-';

String convertLabelToName(String label) {
  return label.toLowerCase().replaceAll(
    _labelWordSeparator,
    _nameWordSeparator,
  );
}

Finder findAppButton(String label) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is AppButton && widget.label == label,
  );
}

Future<void> tapAndSettle(WidgetTester tester, Finder target) async {
  await tapVisible(tester, target);
  await pumpFrames(tester);
}

Future<void> openScenarioSection(
  WidgetTester tester, {
  required SectionRoute route,
  required AppDependencies dependencies,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: tallDesktopSize,
    route: route,
    dependencies: dependencies,
  );
}
