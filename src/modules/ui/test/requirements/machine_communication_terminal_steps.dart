import 'package:agent_orchestration/features/agents/run_agent/runner_link_watch.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_offer.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fakes.dart';
import '../support/watched_terminals.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'machine_communication_ui_world.dart';
import 'runners_ui_dependencies.dart';
import 'terminal_ui_world.dart';

const String _typedCommand = 'hostname';
const String _enterKeys = '\r';

const List<StepDefinition<MachineCommunicationUiWorld>>
machineCommunicationTerminalSteps =
    <StepDefinition<MachineCommunicationUiWorld>>[
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the client {string} is on the network {string}',
        handler: _placeClient,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the runner {string} is on the network {string}',
        handler: _placeRunner,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the user opens a terminal on {string}',
        handler: _openTerminal,
      ),
      StepDefinition<MachineCommunicationUiWorld>(
        pattern: 'the terminal of {string} accepts commands',
        handler: _checkAcceptsCommands,
      ),
    ];

Future<void> _placeClient(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String clientName, String networkName] = captures.texts;
  world.clientName = clientName;
  world.clientNetwork = networkName;
}

Future<void> _placeRunner(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String runnerName, String networkName] = captures.texts;
  expect(networkName, isNot(world.clientNetwork));
  world.terminals.pairRunner(runnerName);
}

Future<void> _openTerminal(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String runnerName = captures.texts.single;
  final TerminalUiWorld terminals = world.terminals;
  await terminals.openRunnerPage(runnerName);
  final FakeRunnerRepository runners =
      terminals.dependencies.runnerRepository as FakeRunnerRepository;
  runners.linksFoundNow[identifyScenarioRunnerDevice(runnerName)] =
      RunnerLink.otherNetwork;
  await world.tester.pump(runnerLinkCheckInterval);
  await terminals.press(find.text(openTerminalLabel));
}

Future<void> _checkAcceptsCommands(
  MachineCommunicationUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WidgetTester tester = world.tester;
  tester.testTextInput.enterText(_typedCommand);
  await tester.sendKeyEvent(LogicalKeyboardKey.enter);
  await pumpFrames(tester);

  final WatchedTerminal terminal =
      world.terminals.terminals.openTerminals.single;
  final String runnerName = captures.texts.single;
  expect(terminal.place.runnerId, identifyScenarioRunnerDevice(runnerName));
  expect(terminal.typedKeys, '$_typedCommand$_enterKeys');
  expect(find.textContaining(_typedCommand, findRichText: true), findsWidgets);
}
