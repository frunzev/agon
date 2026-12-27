import 'package:agent_orchestration/data/models/network_reach.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/screens/settings.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/tab_strip.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../data/node_backed/support/network_reach_node.dart';
import '../screens/settings/support/network_reach_harness.dart';
import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_communication_ui_world.dart';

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
