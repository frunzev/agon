import 'dart:math';

import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/screens/settings.dart';
import 'package:agent_orchestration/widgets/forms/switch_field.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import '../../../support/widget_harness.dart';
import 'protected_files_section_harness.dart';

Finder findNetworkReachToggle() {
  return find.byWidgetPredicate(
    (Widget widget) =>
        widget is SwitchToggle &&
        widget.semanticLabel == connectAcrossNetworksLabel,
  );
}

SwitchToggle readNetworkReachToggle(WidgetTester tester) {
  return tester.widget<SwitchToggle>(findNetworkReachToggle());
}

Future<void> pumpConnections(
  WidgetTester tester,
  Random random, {
  required NetworkReachRepository networkReachRepository,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: randomSectionWidth(random),
    child: ConnectionsSection(
      runners: const <Runner>[],
      networkReachRepository: networkReachRepository,
    ),
  );
  await pumpFrames(tester);
}

Future<void> tapNetworkReachToggle(WidgetTester tester) async {
  await tapVisible(tester, findNetworkReachToggle());
  await pumpFrames(tester);
}
