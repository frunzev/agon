import 'package:agent_orchestration/features/main_window/menu/app_shell.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/slots_indicator.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:flutter/material.dart' hide DataTable;
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/connect_devices/support/random_devices_page.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_roles_devices_page.dart';
import 'machine_roles_ui_world.dart';

const int _describedSlots = 4;
const int _describedBusySlots = 1;
final RegExp _removalWord = RegExp('remov|revok', caseSensitive: false);

const List<StepDefinition<MachineRolesUiWorld>> machineRolesDevicesSteps =
    <StepDefinition<MachineRolesUiWorld>>[
      StepDefinition<MachineRolesUiWorld>(
        pattern:
            'the runner {string} is online with {int} of {int} slots '
            'busy',
        handler: _listRunner,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the list of devices was read {int} minutes ago',
        handler: _ageDeviceList,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user opens Devices',
        handler: _openDevices,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern:
            'the row of {string} shows its name, its role, four slot '
            'squares with one filled and {string}',
        handler: _checkRunnerRow,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'nothing on the page explains what removing or revoking does',
        handler: _checkNoExplanation,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user has the devices {string} and {string}',
        handler: _listTwoDevices,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user opens Devices on {string}',
        handler: _openDevicesOn,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: '{string} stands under {string}',
        handler: _checkLineUnder,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'nothing stands under {string}',
        handler: _checkNothingUnder,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern:
            'the device {string} is used in the workspaces {string} and '
            '{string}',
        handler: _listDeviceInWorkspaces,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the client {string} is in no workspace',
        handler: _listClientOutside,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the page shows how to add {string} from another device',
        handler: _checkAddingAdvice,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'only {string} opens the workspace {string}',
        handler: _listOnlyOpener,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: '{string} shows {string} for {string}',
        handler: _checkSectionShows,
      ),
    ];

Iterable<ListRowMain> _listNameCells(WidgetTester tester, String deviceName) {
  return tester.widgetList<ListRowMain>(
    find.byWidgetPredicate(
      (Widget widget) => widget is ListRowMain && widget.title == deviceName,
    ),
  );
}

Future<void> _listRunner(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [int busy, int total] = captures.numbers;
  world.listDevice(
    name: captures.texts.single,
    role: DeviceRole.runner,
    slots: (busy: busy, total: total),
  );
}

Future<void> _ageDeviceList(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.sinceDevicesWereRead = Duration(minutes: captures.numbers.single);
}

Future<void> _openDevices(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => openDevicesPageOn(world, deviceName: usualClientName, page: devicesPage);

Future<void> _listClientOutside(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.listDevice(
    name: captures.texts.single,
    role: DeviceRole.client,
    workspaceNames: const <String>[],
  );
}

Future<void> _checkAddingAdvice(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String advice = describeAddingFromElsewhere(captures.texts.single);
  expect(find.text(advice), findsOneWidget);
}

Future<void> _checkRunnerRow(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String deviceName, String status] = captures.texts;
  final Finder row = findDeviceRow(workspaceSectionTitle, deviceName);
  final List<Container> squares = world.tester
      .widgetList<Container>(
        find.descendant(
          of: find.descendant(of: row, matching: find.byType(SlotsIndicator)),
          matching: find.byType(Container),
        ),
      )
      .toList();
  final Iterable<Container> filledSquares = squares.where(
    (Container square) => (square.decoration! as BoxDecoration).color != null,
  );

  expect(findTextInRow(row, deviceName), findsOneWidget);
  expect(findTextInRow(row, DeviceRole.runner.label), findsOneWidget);
  expect(findTextInRow(row, status), findsOneWidget);
  expect(squares, hasLength(_describedSlots));
  expect(filledSquares, hasLength(_describedBusySlots));
}

Future<void> _checkNoExplanation(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Iterable<Text> removalTexts = world.tester.widgetList<Text>(
    find.textContaining(_removalWord),
  );
  final Set<String?> shownTexts = <String?>{
    for (final Text text in removalTexts) text.data,
  };

  expect(shownTexts, <String>{'Remove', 'Revoke'});
}

Future<void> _listTwoDevices(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String deviceName in captures.texts) {
    world.listDevice(name: deviceName, role: DeviceRole.client);
  }
}

Future<void> _openDevicesOn(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => openDevicesPageOn(
  world,
  deviceName: captures.texts.single,
  page: devicesPage,
);

Future<void> _checkLineUnder(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String line, String deviceName] = captures.texts;
  final Finder row = findDeviceRow(allDevicesSectionTitle, deviceName);
  final Rect name = world.tester.getRect(findTextInRow(row, deviceName));
  final Rect shownLine = world.tester.getRect(findTextInRow(row, line));

  expect(shownLine.top, greaterThanOrEqualTo(name.bottom));
  expect(shownLine.left, name.left);
}

Future<void> _checkNothingUnder(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Iterable<ListRowMain> nameCells = _listNameCells(
    world.tester,
    captures.texts.single,
  );

  expect(nameCells, isNotEmpty);
  for (final ListRowMain nameCell in nameCells) {
    expect(nameCell.subtitle, isEmpty);
  }
}

Future<void> _listDeviceInWorkspaces(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String deviceName, ...List<String> workspaceNames] = captures.texts;
  world.listDevice(
    name: deviceName,
    role: DeviceRole.client,
    workspaceNames: workspaceNames,
  );
}

Future<void> _listOnlyOpener(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String deviceName, String workspaceName] = captures.texts;
  world.listDevice(
    name: deviceName,
    role: DeviceRole.client,
    workspaceNames: <String>[workspaceName],
  );
  world.listDevice(
    name: usualClientName,
    role: DeviceRole.client,
    workspaceNames: <String>[
      for (final String name in everyWorkspaceName)
        if (name != workspaceName) name,
    ],
  );
}

Future<void> _checkSectionShows(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String sectionTitle, String shown, String deviceName] =
      captures.texts;
  expect(
    findTextInRow(findDeviceRow(sectionTitle, deviceName), shown),
    findsOneWidget,
  );
}
