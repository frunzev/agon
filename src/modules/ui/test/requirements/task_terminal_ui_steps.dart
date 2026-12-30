import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_terminal_panel.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/watched_terminals.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'terminal_ui_steps.dart';
import 'terminal_ui_world.dart';

const List<TerminalUiStep> taskTerminalSteps = <TerminalUiStep>[
  TerminalUiStep(
    pattern: 'the app shows the task {string}',
    handler: _openTask,
  ),
  TerminalUiStep(
    pattern: 'the user opens a terminal from the task {string}',
    handler: _openFromTask,
  ),
  TerminalUiStep(
    pattern: 'the terminal of {string} is open beside the chat',
    handler: _openTaskWithTerminal,
  ),
  TerminalUiStep(
    pattern: 'the terminal of {string} is open in a side panel',
    handler: _openTaskWithTerminal,
  ),
  TerminalUiStep(
    pattern: 'the terminal opens in a side panel of the same window',
    handler: _checkSidePanel,
  ),
  TerminalUiStep(
    pattern: 'the rest of the window still shows the task {string}',
    handler: _checkTaskShown,
  ),
  TerminalUiStep(pattern: 'the user presses {string}', handler: _pressIcon),
  TerminalUiStep(
    pattern: 'the terminal closes',
    handler: _checkTerminalClosed,
  ),
  TerminalUiStep(
    pattern: 'the chat of {string} stays open',
    handler: _checkTaskShown,
  ),
  TerminalUiStep(
    pattern: 'the user moves the panel to the left',
    handler: _moveToTheLeft,
  ),
  TerminalUiStep(
    pattern: 'the user moves the panel to the right',
    handler: _moveToTheRight,
  ),
  TerminalUiStep(
    pattern: 'the terminal shows on the left part of the window',
    handler: _checkOnTheLeft,
  ),
  TerminalUiStep(
    pattern: 'the terminal shows on the right part of the window',
    handler: _checkOnTheRight,
  ),
];

Future<void> _openTask(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTask(captures.texts.single);
}

Future<void> _openFromTask(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.press(find.byTooltip(taskTerminalLabel));
}

Future<void> _openTaskWithTerminal(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _openTask(world, captures, table);
  await _openFromTask(world, captures, table);
  expect(world.panel, findsOneWidget);
}

Future<void> _checkSidePanel(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WatchedTerminal terminal = world.terminals.openTerminals.single;
  final AppRoute page = world.navigation.currentRoute;
  expect(TaskRunRoute(terminal.place.runId!), page);

  final Rect panel = world.tester.getRect(world.panel);
  final Rect chat = world.tester.getRect(find.byType(ConversationView));
  expect(panel.overlaps(chat), isFalse);
}

Future<void> _checkTaskShown(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String title = captures.texts.single;
  expect(world.navigation.currentRoute, TaskRunRoute(identifyLiveRun(title)));
  expect(
    find.descendant(
      of: find.byType(RunPageHeader),
      matching: find.text(title),
    ),
    findsOneWidget,
  );
  final Size chat = world.tester.getSize(find.byType(ConversationView));
  expect(chat.isEmpty, isFalse);
  expect(find.byType(ChatComposer), findsOneWidget);
}

Future<void> _pressIcon(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.press(find.byTooltip(captures.texts.single));
}

Future<void> _checkTerminalClosed(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.panel, findsNothing);
  expect(world.terminals.openTerminals, isEmpty);
}

Future<void> _moveToTheLeft(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.press(find.byTooltip(moveTerminalLeftLabel));
}

Future<void> _moveToTheRight(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _moveToTheLeft(world, captures, table);
  await world.press(find.byTooltip(moveTerminalRightLabel));
}

Future<void> _checkOnTheLeft(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final (double panelCenter, double chatCenter) = _findCenters(world);
  expect(panelCenter, lessThan(chatCenter));
}

Future<void> _checkOnTheRight(
  TerminalUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final (double panelCenter, double chatCenter) = _findCenters(world);
  expect(panelCenter, greaterThan(chatCenter));
}

(double, double) _findCenters(TerminalUiWorld world) {
  final Offset panel = world.tester.getCenter(world.panel);
  final Offset chat = world.tester.getCenter(find.byType(ConversationView));
  return (panel.dx, chat.dx);
}
