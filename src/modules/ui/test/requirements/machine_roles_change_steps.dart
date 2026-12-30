import 'package:agent_orchestration/features/devices/change_role/change_device_role_dialog.dart';
import 'package:agent_orchestration/features/devices/pair_device/setup_role_screen.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/connect_devices/support/random_devices_page.dart';
import '../support/app_harness.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_roles_devices_page.dart';
import 'machine_roles_ui_world.dart';

const List<StepDefinition<MachineRolesUiWorld>> machineRolesChangeSteps =
    <StepDefinition<MachineRolesUiWorld>>[
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user chooses {string} for {string} and picks {string}',
        handler: _changeRole,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the list shows {string} as a client and runner',
        handler: _checkClientAndRunner,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: '{string} lost its app data and tries to pair again',
        handler: _pairAgain,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user looks at the request on {string}',
        handler: _openRequest,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the request says that it replaces {string}',
        handler: _checkReplacement,
      ),
    ];

Future<void> _changeRole(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String action, String deviceName, String roleWord] = captures.texts;
  final WidgetTester tester = world.tester;
  final PairedMachine machine = world.pairedMachine;
  final String choiceTitle = describeSetupRoleChoice(
    role: convertRoleWord(roleWord),
    deviceKind: 'computer',
  ).title;
  final Finder dialog = find.byType(ChangeDeviceRoleDialog);
  world.listDevice(name: machine.name, role: machine.role);
  await openDevicesPageOn(
    world,
    deviceName: usualClientName,
    page: devicesPage,
  );

  await tapVisible(
    tester,
    find.descendant(
      of: findDeviceRow(allDevicesSectionTitle, deviceName),
      matching: find.byTooltip(action),
    ),
  );
  await pumpFrames(tester);
  await tapVisible(
    tester,
    find.descendant(of: dialog, matching: find.text(choiceTitle)),
  );
  await pumpFrames(tester);
  await tapVisible(
    tester,
    find.descendant(of: dialog, matching: find.text(action)),
  );
  await pumpFrames(tester);
}

Future<void> _checkClientAndRunner(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder row = findDeviceRow(
    allDevicesSectionTitle,
    captures.texts.single,
  );
  expect(findTextInRow(row, DeviceRole.clientAndRunner.label), findsOneWidget);
}

Future<void> _pairAgain(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String deviceName = captures.texts.single;
  world.listDevice(name: deviceName, role: DeviceRole.runner);
  world.replacedDeviceName = deviceName;
}

Future<void> _openRequest(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => openDevicesPageOn(
  world,
  deviceName: captures.texts.single,
  page: const PairingApprovalRoute(),
);

Future<void> _checkReplacement(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.textContaining(
      'same device as ${captures.texts.single}, so it replaces that one',
    ),
    findsOneWidget,
  );
}
