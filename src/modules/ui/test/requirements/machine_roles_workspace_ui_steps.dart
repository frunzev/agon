import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_identifiers.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_roles_ui_world.dart';
import 'page_ui_steps.dart';

const WorkspaceId _openWorkspace = GalleryWorkspaceIds.acme;

const List<StepDefinition<MachineRolesUiWorld>> machineRolesWorkspaceSteps =
    <StepDefinition<MachineRolesUiWorld>>[
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the open workspace uses {string}',
        handler: _checkUsed,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the open workspace does not use {string}',
        handler: _leaveOut,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user presses {string} for {string}',
        handler: _pressInRow,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the open workspace no longer uses {string}',
        handler: _checkNotUsed,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: '{string} is still paired',
        handler: _checkPaired,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: '{string} is no longer paired',
        handler: _checkRevoked,
      ),
    ];

Future<void> _checkUsed(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(isUsedInOpenWorkspace(world, captures.texts.single), isTrue);
}

Future<void> _leaveOut(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => leaveOutOfOpenWorkspace(world, captures.texts.single);

Future<void> _pressInRow(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String label, String deviceName] = captures.texts;
  await pressInDeviceRow(world, label: label, deviceName: deviceName);
}

Future<void> _checkNotUsed(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(isUsedInOpenWorkspace(world, captures.texts.single), isFalse);
}

Future<void> _checkPaired(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPageDevice(world, captures.texts.single).revoked, isFalse);
}

Future<void> _checkRevoked(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPageDevice(world, captures.texts.single).revoked, isTrue);
}

Device findPageDevice(MachineRolesUiWorld world, String name) {
  return findNamedDevice(world.app.dependencies, name);
}

bool isUsedInOpenWorkspace(MachineRolesUiWorld world, String name) {
  return findPageDevice(world, name).workspaces.contains(_openWorkspace);
}

Future<void> leaveOutOfOpenWorkspace(
  MachineRolesUiWorld world,
  String name,
) async {
  await world.app.dependencies.deviceRepository.removeDeviceFromWorkspace(
    findPageDevice(world, name).id,
    _openWorkspace,
  );
}

Future<void> pressInDeviceRow(
  MachineRolesUiWorld world, {
  required String label,
  required String deviceName,
}) {
  final Finder buttons = findPressable(label);
  final int buttonCount = buttons.evaluate().length;
  for (int i = 0; i < buttonCount; i += 1) {
    final Finder button = buttons.at(i);
    if (_isBesideName(world.tester, button, deviceName)) {
      return pressOn(world.tester, button);
    }
  }
  throw StateError('the row of $deviceName has no button $label');
}

bool _isBesideName(WidgetTester tester, Finder button, String deviceName) {
  final Finder list = find.ancestor(
    of: button,
    matching: find.byType(ResponsiveList),
  );
  final Finder name = find.descendant(
    of: list,
    matching: find.text(deviceName),
  );
  if (name.evaluate().isEmpty) {
    return false;
  }

  final Rect namePlace = tester.getRect(name);
  final Rect buttonPlace = tester.getRect(button);
  return namePlace.top < buttonPlace.bottom &&
      buttonPlace.top < namePlace.bottom;
}
