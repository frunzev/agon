import 'package:agent_orchestration/features/main_window/settings/computer_permissions_section.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/saved_switch_harness.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/recording_runner_presence.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'settings_ui_steps.dart';
import 'settings_ui_world.dart';

const List<SettingsUiStep> computerPermissionSteps = <SettingsUiStep>[
  SettingsUiStep(
    pattern: 'the user opened the permissions of this computer',
    handler: _openPermissions,
  ),
  SettingsUiStep(pattern: '{string} is off there', handler: _checkOff),
  SettingsUiStep(pattern: 'the user turns {string} on', handler: _turnOn),
  SettingsUiStep(
    pattern: '{string} is on the next time the user opens the permissions',
    handler: _checkOnLater,
  ),
  SettingsUiStep(
    pattern: 'the page shows no permissions of this computer',
    handler: _checkNoPermissions,
  ),
];

Future<void> _openPermissions(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.useComputer(
    GalleryDeviceIds.oldMacbook,
    RecordedRunnerPresence(isStartAtLoginChosen: false),
  );
  await world.openTab(SettingsTab.agents);
  expect(find.text(computerPermissionsTitle), findsOneWidget);
}

Future<void> _checkOff(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readSwitch(world.tester, captures.texts.single).value, isFalse);
}

Future<void> _turnOn(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapSwitch(world.tester, captures.texts.single);
}

Future<void> _checkOnLater(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.pumpWidget(const SizedBox.shrink());
  await world.openTab(SettingsTab.agents);
  expect(readSwitch(world.tester, captures.texts.single).value, isTrue);
}

Future<void> _checkNoPermissions(
  SettingsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTab(SettingsTab.agents);
  expect(find.text(computerPermissionsTitle), findsNothing);
}
