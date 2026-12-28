import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/presentation/runner_text.dart';
import 'package:agent_orchestration/screens/runners.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/startup/startup_pages.dart';
import 'package:agent_orchestration/widgets/notice_banner.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/server_group_repositories.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_communication_ui_world.dart';
import 'runners_ui_dependencies.dart';
import 'runners_ui_world.dart';

const List<StepDefinition<MachineCommunicationUiWorld>>
machineCommunicationNetworksSteps =
    <StepDefinition<MachineCommunicationUiWorld>>[
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'a direct link between {string} and {string} is impossible',
        handler: _blockLink,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the user opens {string} on {string}',
        handler: _openRunner,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the app says that these two networks cannot connect',
        handler: _checkBlockedNetworks,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'it says that both machines connect on the same network',
        handler: _checkSameNetworkNeed,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the app says that {string} cannot be reached',
        handler: _openBlockedRunner,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: '{string} moves to the network of {string}',
        handler: _joinNetwork,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the message is gone',
        handler: _checkMessageGone,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: '{string} shows as online',
        handler: _checkOnline,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: '{string} cannot reach the app server',
        handler: _loseServer,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the user opens the section {string} on {string}',
        handler: _openSection,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the app asks {string} to join the network of the app server',
        handler: _checkNetworkHint,
      ),
    ];

void _pairBlockedRunner(MachineCommunicationUiWorld world, String runnerName) {
  final AppDependencies dependencies = buildRunnersUiDependencies(
    runners: <PairedRunner>[(name: runnerName, isOnline: true)],
    tasks: const <RunningTask>[],
  );
  final FakeRunnerRepository runners =
      dependencies.runnerRepository as FakeRunnerRepository;
  runners.linksFoundNow[identifyScenarioRunnerDevice(runnerName)] =
      RunnerLink.unreachable;
  world.networkDependencies = dependencies;
}

Future<void> _openRunnerPage(
  MachineCommunicationUiWorld world,
  String runnerName,
) async {
  await world.tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    world.tester,
    size: desktopSize,
    route: RunnerDetailRoute(identifyScenarioRunnerDevice(runnerName)),
    dependencies: world.networkDependencies,
  );
  await pumpFrames(world.tester);
}

Future<void> _blockLink(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _pairBlockedRunner(world, captures.texts.last);
}

Future<void> _openRunner(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.runnerName = captures.texts.first;
  await _openRunnerPage(world, world.runnerName);
}

Future<void> _checkBlockedNetworks(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.widgetWithText(NoticeBanner, networksCannotConnectTitle),
    findsOneWidget,
  );
}

Future<void> _checkSameNetworkNeed(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(describeSameNetworkNeed(world.runnerName)), findsOneWidget);
}

Future<void> _openBlockedRunner(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _pairBlockedRunner(world, captures.texts.single);
  await _openRunner(world, captures, table);
  await _checkBlockedNetworks(world, captures, table);
}

Future<void> _joinNetwork(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final FakeRunnerRepository runners =
      world.networkDependencies.runnerRepository as FakeRunnerRepository;
  runners.linksFoundNow[identifyScenarioRunnerDevice(captures.texts.last)] =
      RunnerLink.localNetwork;
  await world.tester.pump(runnerLinkCheckInterval);
  await pumpFrames(world.tester);
}

Future<void> _checkMessageGone(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(networksCannotConnectTitle), findsNothing);
}

Future<void> _checkOnline(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(captures.texts.single), findsWidgets);
  expect(find.textContaining('Online', findRichText: true), findsWidgets);
}

Future<void> _loseServer(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.startProblem = AppServerUnreachable(silentServerTitle);
  world.networkDependencies = buildDependenciesWithServerDown();
}

Future<void> _openSection(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await pumpApp(
    world.tester,
    size: phoneSize,
    route: SectionRoute(AppSection.decode(captures.texts.first)),
    dependencies: world.networkDependencies,
  );
}

Future<void> _checkNetworkHint(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.textContaining(serverNetworkHint), findsOneWidget);
}
