import 'package:agent_orchestration/features/devices/pair_device/setup_role_screen.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/form_finders.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_roles_ui_world.dart';
import 'page_ui_steps.dart';

const String _pairingCode = '4F7K2-Q9XMD';

const List<StepDefinition<MachineRolesUiWorld>> machineRolesSetupSteps =
    <StepDefinition<MachineRolesUiWorld>>[
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the user picks the role {string} and pairs the device',
        handler: _pairWithRole,
      ),
      StepDefinition<MachineRolesUiWorld>(
        pattern: 'the app says that the device now has the role {string}',
        handler: _checkShownRole,
      ),
    ];

Finder findRoleChoice(DeviceRole role) {
  return find.text(
    describeSetupRoleChoice(
      role: role,
      deviceKind: describeThisDeviceKind(defaultTargetPlatform),
    ).title,
  );
}

Future<void> pairThisDevice(WidgetTester tester) async {
  final String deviceKind = describeThisDeviceKind(defaultTargetPlatform);
  await enterFieldText(tester, label: 'Pairing code', text: _pairingCode);
  await pressOn(tester, find.text('Pair this $deviceKind'));
}

void expectPairedAs(DeviceRole role) {
  final String deviceKind = describeThisDeviceKind(defaultTargetPlatform);
  final String roleWithArticle = describeRoleWithArticle(role);
  expect(
    find.text('This $deviceKind is now $roleWithArticle'),
    findsOneWidget,
  );
}

Future<void> _pairWithRole(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DeviceRole role = convertRoleWord(captures.texts.single);
  await pressOn(world.tester, findRoleChoice(role));
  await pressOn(world.tester, findPressable('Continue'));
  await pairThisDevice(world.tester);
}

Future<void> _checkShownRole(
  MachineRolesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expectPairedAs(convertRoleWord(captures.texts.single));
}
