import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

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
