import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/network_reach_switch.dart';
import 'package:agent_orchestration/features/main_window/settings/computer_permissions_section.dart';
import 'package:agent_orchestration/features/projects/hide_files/protected_files_section.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/computer_permission_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/network_reach_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/computer_permission.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/protected_files_section_harness.dart';
import '../features/main_window/settings/support/saved_switch_harness.dart';
import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/stack_node_commands.dart';
import 'support/stack_settings.dart';
import 'support/stack_waiting.dart';
import 'support/stack_workspace_listings.dart';

const int _switchCount = 3;
const int _patternCount = 3;
const int _patternNumbers = 100000;
const String _addLabel = 'Add';
const String _resetLabel = 'Reset to defaults';

node.RunnerSettings _localRunner() {
  return node.RunnerSettings(
    labels: const <String>['mac'],
    slotCapacity: 1,
    sandbox: const node.LocalProcessSandbox(),
    cloneUrlTemplate: null,
    passedEnvironment: const <String>[],
  );
}

Future<List<String>> _readHiddenFiles(
  WidgetTester tester,
  RealStack stack,
) async {
  final List<node.WorkspaceView> workspaces = await listNodeWorkspaces(
    tester,
    stack: stack,
  );
  return workspaces.single.workspace.protectedFiles;
}

Future<bool> _readIsAllowed(
  WidgetTester tester, {
  required RealStack stack,
  required ComputerPermission permission,
}) {
  return executeOnNode(
    tester,
    stack: stack,
    command: ComputerPermissionCommand(permission: permission),
  );
}

Future<void> _tapSwitchUntil(
  WidgetTester tester, {
  required String label,
  required bool isOn,
}) async {
  await tapWhenShown(tester, findSwitch(label));
  await waitUntilTrue(
    tester,
    description: '"$label" to be ${isOn ? 'on' : 'off'}',
    isReached: () => readSwitch(tester, label).value == isOn,
  );
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_hidden_files_property_the_node_keeps_what_the_page_shows',
    (WidgetTester tester) async {
      final Random random = seededRandom(8111);
      final RealStack stack = await RealStack.openWithAccount(tester);
      await openSettingsTab(
        tester,
        tabLabel: SettingsTab.hiddenFiles.label,
        expected: find.text(_resetLabel),
      );
      final List<String> defaults = await _readHiddenFiles(tester, stack);
      final Finder entry = find.descendant(
        of: find.byType(ProtectedFilesSection),
        matching: find.byType(TextField),
      );

      final List<String> added = <String>[
        for (int i = 0; i < _patternCount; i += 1)
          '*.hidden-$i-${random.nextInt(_patternNumbers)}',
      ];
      for (final String pattern in added) {
        await tester.enterText(entry, pattern);
        await tapAndWait(
          tester,
          find.text(_addLabel),
          expected: find.widgetWithText(ProtectedFilesSection, pattern),
        );
        await waitUntilTrue(
          tester,
          description: 'the entry to be empty again',
          isReached: () =>
              tester.widget<TextField>(entry).controller!.text.isEmpty,
        );
      }
      expect(
        await _readHiddenFiles(tester, stack),
        unorderedEquals(<String>[...defaults, ...added]),
      );

      final String removed = pickOne(random, added);
      final int position = (await _readHiddenFiles(
        tester,
        stack,
      )).indexOf(removed);
      await tapWhenShown(tester, findRemoveButtons().at(position));
      await waitUntilGone(tester, find.text(removed));
      expect(
        await _readHiddenFiles(tester, stack),
        unorderedEquals(<String>[
          ...defaults,
          ...added.where((String pattern) => pattern != removed),
        ]),
      );

      await tapWhenShown(tester, find.text(_resetLabel));
      for (final String pattern in added) {
        await waitUntilGone(tester, find.text(pattern));
      }
      expect(await _readHiddenFiles(tester, stack), unorderedEquals(defaults));
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_network_reach_property_the_node_follows_the_switch',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openWithAccount(tester);
      await openSettingsTab(
        tester,
        tabLabel: SettingsTab.server.label,
        expected: findSwitch(connectAcrossNetworksLabel),
      );

      for (int i = 0; i < _switchCount; i += 1) {
        final bool wasOn = readSwitch(
          tester,
          connectAcrossNetworksLabel,
        ).value;
        await _tapSwitchUntil(
          tester,
          label: connectAcrossNetworksLabel,
          isOn: !wasOn,
        );
        final NetworkReach reach = await executeOnNode(
          tester,
          stack: stack,
          command: const NetworkReachCommand(),
        );
        expect(reach == NetworkReach.anyNetwork, !wasOn);
      }
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_computer_permissions_property_each_is_off_until_turned_on',
    (WidgetTester tester) async {
      final RealStack stack = await RealStack.openAsRunner(
        tester,
        runner: _localRunner(),
      );
      await openSettingsTab(
        tester,
        tabLabel: SettingsTab.agents.label,
        expected: find.text(computerPermissionsTitle),
      );

      for (final ComputerPermission permission in ComputerPermission.values) {
        final String label = describeComputerPermission(permission);
        await waitUntilShown(tester, findSwitch(label));
        expect(readSwitch(tester, label).value, isFalse);
        for (final bool isOn in <bool>[true, false, true]) {
          await _tapSwitchUntil(tester, label: label, isOn: isOn);
          final bool isAllowed = await _readIsAllowed(
            tester,
            stack: stack,
            permission: permission,
          );
          expect(isAllowed, isOn);
        }
      }
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
