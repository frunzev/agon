import 'package:agent_orchestration/features/tasks/use_terminal/choose_terminal_runner_dialog.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_offer.dart';
import 'package:agent_orchestration/features/workspaces/choose_devices/workspace_devices_section.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/watched_terminals.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'runners_ui_dependencies.dart';
import 'terminal_ui_world.dart';

typedef TerminalUiStep = StepDefinition<TerminalUiWorld>;

const List<TerminalUiStep> runnerTerminalSteps = <TerminalUiStep>[
  TerminalUiStep(
    pattern: 'the runner {string} is online',
    handler: _pairRunners,
  ),
  TerminalUiStep(
    pattern: 'the runners {string} and {string} are paired',
    handler: _pairRunners,
  ),
  TerminalUiStep(
    pattern: 'the runners {string} and {string} are online',
    handler: _pairRunners,
  ),
  TerminalUiStep(
    pattern: 'the runner {string} stopped answering',
    handler: _pairSilentRunner,
  ),
  TerminalUiStep(
    pattern: 'the user opens a terminal from the page of {string}',
    handler: _openFromRunnerPage,
  ),
  TerminalUiStep(
    pattern: 'the terminal of {string} shows on its own page',
    handler: _checkRunnerTerminalPage,
  ),
  TerminalUiStep(
    pattern: 'the user opens the runners screen',
    handler: _openRunnersScreen,
  ),
  TerminalUiStep(
    pattern: '{string} and {string} each offer {string}',
    handler: _checkBothOffer,
  ),
  TerminalUiStep(
    pattern: '{string} does not offer {string}',
    handler: _checkNoOffer,
  ),
  TerminalUiStep(
    pattern: 'the user starts a new terminal',
    handler: _startNewTerminal,
  ),
  TerminalUiStep(
    pattern: 'the app asks to choose {string} or {string}',
    handler: _checkRunnerChoice,
  ),
  TerminalUiStep(
    pattern: 'choosing {string} opens a terminal on {string}',
    handler: _chooseRunner,
  ),
];

Future<void> _pairRunners(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  captures.texts.forEach(world.pairRunner);
}

Future<void> _pairSilentRunner(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.pairSilentRunner(captures.texts.single);
}

Future<void> _openFromRunnerPage(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openRunnerPage(captures.texts.single);
  await world.press(find.text(openTerminalLabel));
}

Future<void> _checkRunnerTerminalPage(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _checkTerminalOn(world, captures.texts.single);
}

void _checkTerminalOn(TerminalUiWorld world, String runnerName) {
  final WatchedTerminal terminal = world.terminals.openTerminals.single;
  expect(terminal.place.runnerId, identifyScenarioRunnerDevice(runnerName));
  expect(terminal.place.runId, isNull);
  expect(
    world.navigation.currentRoute,
    RunnerTerminalRoute(identifyScenarioRunnerDevice(runnerName)),
  );
  expect(
    find.descendant(of: world.panel, matching: find.text(runnerName)),
    findsOneWidget,
  );
}

Future<void> _openRunnersScreen(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openRunnersScreen();
}

int _countOffersBeside(
  TerminalUiWorld world,
  String runnerName,
  String offer,
) {
  final Rect name = world.tester.getRect(
    find.descendant(
      of: find.byType(WorkspaceDevicesSection),
      matching: find.text(runnerName),
    ),
  );
  int offerCount = 0;
  for (final Element element in find.byTooltip(offer).evaluate()) {
    final RenderBox box = element.renderObject! as RenderBox;
    final double center = box.localToGlobal(box.size.center(Offset.zero)).dy;
    if (center > name.top && center < name.bottom + name.height) {
      offerCount += 1;
    }
  }
  return offerCount;
}

Future<void> _checkBothOffer(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String firstRunner, String secondRunner, String offer] =
      captures.texts;
  expect(_countOffersBeside(world, firstRunner, offer), 1);
  expect(_countOffersBeside(world, secondRunner, offer), 1);
  expect(find.byTooltip(offer), findsNWidgets(2));
}

Future<void> _checkNoOffer(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String runnerName, String offer] = captures.texts;
  expect(find.text(runnerName), findsWidgets);
  expect(find.byTooltip(offer), findsNothing);
}

Future<void> _startNewTerminal(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openRunnersScreen();
  await world.press(find.text(newTerminalLabel));
}

Finder _findChoice(String runnerName) {
  return find.descendant(
    of: find.byType(ChooseTerminalRunnerDialog),
    matching: find.text(runnerName),
  );
}

Future<void> _checkRunnerChoice(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String runnerName in captures.texts) {
    expect(_findChoice(runnerName), findsOneWidget);
  }
}

Future<void> _chooseRunner(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String chosenRunner, String openedRunner] = captures.texts;
  await world.press(_findChoice(chosenRunner));
  _checkTerminalOn(world, openedRunner);
}
