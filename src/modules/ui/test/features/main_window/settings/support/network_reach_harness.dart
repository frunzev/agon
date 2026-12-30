import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/connections_section.dart';
import 'package:agent_orchestration/features/devices/connect_devices/network_reach_switch.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/widget_harness.dart';
import 'protected_files_section_harness.dart';
import 'saved_switch_harness.dart';

Finder findNetworkReachToggle() => findSwitch(connectAcrossNetworksLabel);

SwitchToggle readNetworkReachToggle(WidgetTester tester) {
  return readSwitch(tester, connectAcrossNetworksLabel);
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

Future<void> tapNetworkReachToggle(WidgetTester tester) {
  return tapSwitch(tester, connectAcrossNetworksLabel);
}
