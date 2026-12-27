import 'dart:math';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_devices.dart';
import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/literal_variation.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'machine_roles_setup_steps.dart';
import 'machine_roles_ui_steps.dart';
import 'machine_roles_ui_world.dart';
import 'machine_roles_workspace_ui_steps.dart';
import 'page_ui_steps.dart';
import 'random_runner_literals.dart';

const String _machineLiteral = 'home-pc';
const String _screenScenario = "Only a client machine shows the app's screens";
const String _roleChangeScenario =
    'The user picks the new role in the list of devices';
const int _mostChangesOfMind = 3;
const List<String> _screenRowValues = <String>[
  'Client, shows tasks and approvals',
  'Client and runner, shows tasks and approvals',
  'Runner, shows only its runner status',
];

Device _pickOtherDevice(Random random) {
  return pickOne(random, galleryDevices.skip(1).toList());
}

Future<void> _runMachineRolesUiScenario(
  WidgetTester tester,
  Scenario scenario,
) async {
  try {
    await runScenario<MachineRolesUiWorld>(
      scenario: scenario,
      steps: <MachineRolesUiStep>[
        ...listMachineRolesUiSteps(),
        ...machineRolesWorkspaceSteps,
        ...listPageSteps<MachineRolesUiWorld>(),
      ],
      world: MachineRolesUiWorld(tester: tester),
    );
  } finally {
    debugDefaultTargetPlatformOverride = null;
  }
}

void main() {
  final Feature feature = loadRequirementFeature(machineRolesFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runMachineRolesUiScenario(tester, scenario);
    });
  }

  testWidgets('test_role_screens_property_follow_the_paired_role', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(150101);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String rowValues = pickOne(random, _screenRowValues);
      final Scenario scenario = findMachineRolesUiScenario(
        '$_screenScenario ($rowValues)',
      );
      final Scenario variedScenario = varyScenarioLiterals(
        scenario,
        <String, String>{_machineLiteral: randomRunnerName(random)},
      );
      await _runMachineRolesUiScenario(tester, variedScenario);
    }
  });

  testWidgets('test_role_of_a_new_device_property_the_last_pick_counts', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(150103);
    debugDefaultTargetPlatformOverride = computerPlatform;
    try {
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final MachineRolesUiWorld world = MachineRolesUiWorld(tester: tester);
        await world.app.openApp(const SetupRoleRoute());

        DeviceRole role = pickOne(random, DeviceRole.values);
        await pressOn(tester, findRoleChoice(role));
        final int changesOfMind = random.nextInt(_mostChangesOfMind);
        for (int change = 0; change < changesOfMind; change += 1) {
          role = pickOne(random, DeviceRole.values);
          await pressOn(tester, findRoleChoice(role));
        }
        await pressOn(tester, findPressable('Continue'));
        await pairThisDevice(tester);

        expectPairedAs(role);
      }
    } finally {
      debugDefaultTargetPlatformOverride = null;
    }
  });

  testWidgets('test_change_role_property_lists_any_device_with_its_new_role', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(150102);
    final Scenario scenario = findMachineRolesUiScenario(_roleChangeScenario);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Scenario variedScenario = varyScenarioLiterals(
        scenario,
        <String, String>{_machineLiteral: randomRunnerName(random)},
      );
      await _runMachineRolesUiScenario(tester, variedScenario);
    }
  });

  testWidgets('test_remove_device_property_it_stays_paired_and_can_return', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827201);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MachineRolesUiWorld world = MachineRolesUiWorld(tester: tester);
      final String deviceName = _pickOtherDevice(random).name;
      await world.app.openApp(const SectionRoute(AppSection.devices));

      await pressInDeviceRow(world, label: 'Remove', deviceName: deviceName);
      expect(isUsedInOpenWorkspace(world, deviceName), isFalse);
      expect(findPageDevice(world, deviceName).revoked, isFalse);

      await pressOn(tester, findPressable('Add a device'));
      await pressInDeviceRow(world, label: 'Add', deviceName: deviceName);
      expect(isUsedInOpenWorkspace(world, deviceName), isTrue);
    }
  });

  testWidgets('test_revoke_device_property_only_the_confirmed_one_goes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827202);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final MachineRolesUiWorld world = MachineRolesUiWorld(tester: tester);
      final Device chosen = _pickOtherDevice(random);
      final bool isConfirmed = random.nextBool();
      await world.app.openApp(const SectionRoute(AppSection.devices));

      await pressInDeviceRow(world, label: 'Revoke', deviceName: chosen.name);
      await pressOn(
        tester,
        findPressable(isConfirmed ? 'Revoke device' : 'Keep device'),
      );

      for (final Device device in galleryDevices) {
        final bool isGone = isConfirmed && device.id == chosen.id;
        expect(findPageDevice(world, device.name).revoked, isGone);
      }
    }
  });
}
