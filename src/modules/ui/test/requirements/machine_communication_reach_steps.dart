import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/tab_strip.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/pair_device/pairing_code_entry_probe.dart';
import '../features/main_window/settings/support/network_reach_harness.dart';
import '../features/main_window/settings/support/saved_switch_harness.dart';
import '../features/main_window/startup/support/failing_startup_gate.dart';
import '../shared/data/node_backed/support/network_reach_node.dart';
import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/form_finders.dart';
import '../support/random_inputs.dart';
import '../support/widget_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_communication_ui_world.dart';

const int _entrySeed = 1811801;

const List<StepDefinition<MachineCommunicationUiWorld>>
machineCommunicationReachSteps = <StepDefinition<MachineCommunicationUiWorld>>[
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: '{string} is on in the settings of {string}',
    handler: _openSettingsWithReachOn,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: 'the user turns it off',
    handler: _turnReachOff,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: 'the settings of {string} show it off',
    handler: _checkReachOff,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: 'it is still off after {string} restarts',
    handler: _checkReachOffAfterRestart,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: 'the new machine {string} asks for a pairing code',
    handler: _showPairingCodeEntry,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: 'the app server does not answer {string}',
    handler: _showSilentServer,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: 'the user turns on {string} there',
    handler: _turnReachOnThere,
  ),
  StepDefinition<MachineCommunicationUiWorld>(
    pattern: '{string} connects across networks',
    handler: _checkReachOnThere,
  ),
];

Future<void> _openServerSettings(MachineCommunicationUiWorld world) async {
  final WidgetTester tester = world.tester;
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: const SectionRoute(AppSection.settings),
    dependencies: replaceRepositories(
      buildGalleryDependencies(),
      networkReachRepository: NodeBackedNetworkReachRepository(
        channel: world.networkReachNode.channel,
      ),
    ),
  );
  await tapVisible(
    tester,
    find.descendant(
      of: find.byType(TabStrip),
      matching: find.text(SettingsTab.server.label),
    ),
  );
  await pumpFrames(tester);
}

Future<void> _openSettingsWithReachOn(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.networkReachNode = NetworkReachNode(
    savedReach: NetworkReach.anyNetwork,
  );
  await _openServerSettings(world);

  expect(find.text(captures.texts.first), findsOneWidget);
  expect(readNetworkReachToggle(world.tester).value, isTrue);
}

Future<void> _turnReachOff(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapNetworkReachToggle(world.tester);
}

Future<void> _checkReachOff(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readNetworkReachToggle(world.tester).value, isFalse);
  expect(world.networkReachNode.savedReach, NetworkReach.sameNetworkOnly);
}

Future<void> _checkReachOffAfterRestart(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _openServerSettings(world);
  await _checkReachOff(world, captures, table);
}

Future<void> _showPairingCodeEntry(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final PairingCodeEntryProbe probe = randomPairingCodeEntryProbe(
    seededRandom(_entrySeed),
  );
  world.reachBeforeStart = probe.networkReach;
  await pumpScrollableAtWidth(
    world.tester,
    width: desktopWidth,
    child: probe.build(),
  );
  await pumpFrames(world.tester);
}

Future<void> _showSilentServer(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.reachBeforeStart = world.appStarts.networkReach;
  await pumpGateFailingWith(
    world.tester,
    size: desktopSize,
    starts: world.appStarts,
    problem: AppServerUnreachable(silentServerTitle),
  );
  await pumpFrames(world.tester);
}

Future<void> _turnReachOnThere(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String label = captures.texts.single;
  expect(readSwitch(world.tester, label).value, isFalse);
  await tapSwitch(world.tester, label);
}

Future<void> _checkReachOnThere(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readNetworkReachToggle(world.tester).value, isTrue);
  expect(world.reachBeforeStart.savedReach, NetworkReach.anyNetwork);
}
