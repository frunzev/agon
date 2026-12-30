import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_panel.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/message_box_notes.dart';
import 'package:agent_orchestration/shared/widgets/lists/stacked_list_row.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/message_box_menus.dart';
import '../support/rules/agent_kind_label.dart';
import '../support/watched_terminals.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'task_window_ui_world.dart';
import 'workflows_ui_dependencies.dart';

const int _longChatMessageCount = 80;

typedef TaskWindowUiStep = StepDefinition<TaskWindowUiWorld>;

String _describeMessage(int number) => 'Message number $number';

Future<void> _saveWorkedTask(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.stepStatus = StepStatus.running;
}

Future<void> _openTask(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTask(captures.texts.single);
}

Future<void> _checkAgentChat(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final ConversationView chat = world.tester.widget(
    find.byType(ConversationView),
  );
  expect(chat.step.name, labelAgentKind(AgentKind.claudeCode));
}

Future<void> _checkNoStepList(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(StackedListRow), findsNothing);

  final Rect chat = world.tester.getRect(find.byType(ConversationView));
  final Rect messageBox = world.tester.getRect(find.byType(ChatComposer));
  expect(chat.left, messageBox.left);
  expect(chat.right, messageBox.right);
}

Future<void> _writeLongChat(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (int number = 1; number <= _longChatMessageCount; number += 1) {
    world.addLine('Said: ${_describeMessage(number)}', null);
  }
}

Future<void> _checkNewestInView(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect chat = world.tester.getRect(find.byType(ConversationView));
  final Rect newest = world.tester.getRect(
    find.text(_describeMessage(_longChatMessageCount), findRichText: true),
  );
  final Rect oldest = world.tester.getRect(
    find.text(_describeMessage(1), findRichText: true),
  );
  expect(newest.top, greaterThanOrEqualTo(chat.top));
  expect(newest.bottom, lessThanOrEqualTo(chat.bottom));
  expect(oldest.bottom, lessThan(chat.top));
}

Future<void> _saveTwoAgentWorkflow(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String firstAgent, String secondAgent] = captures.texts;
  installRunningWorkflow(
    world,
    title: title,
    agents: <PlacedAgent>[
      (agentName: firstAgent, runnerName: 'office-pc'),
      (agentName: secondAgent, runnerName: 'studio-pc'),
    ],
  );
}

Future<void> _chooseAgent(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String agentName, String title] = captures.texts;
  await world.openTask(title);
  await chooseInBox(
    world.tester,
    box: find.byType(ChatComposer),
    menuLabel: stepMenuLabel,
    optionLabel: agentName,
  );
}

Future<void> _checkChatWith(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final ConversationView chat = world.tester.widget(
    find.byType(ConversationView),
  );
  expect(chat.step.name, captures.texts.single);
}

Future<void> _checkWorkingAgent(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String agentName, String title] = captures.texts;
  await world.openTask(title);
  final RunStep working = world.openedRun.steps.singleWhere(
    (RunStep step) => step.status == StepStatus.running,
  );
  expect(working.name, agentName);
}

Future<void> _checkMessageReader(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.descendant(
      of: find.byType(ChatComposer),
      matching: find.text(describeMessageReader(captures.texts.single)),
    ),
    findsOneWidget,
  );
}

Future<void> _pressIcon(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTask('Fix login');
  await world.tester.tap(find.byTooltip(captures.texts.single));
  await pumpFrames(world.tester);
}

Future<void> _checkOpenedFiles(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AppRoute route = world.navigation.currentRoute;
  expect(route, isA<ProjectFilesRoute>());
  expect(world.openedRun.worktreeBranch, isNotNull);
  expect((route as ProjectFilesRoute).branch, world.openedRun.worktreeBranch);
}

Future<void> _checkOpenedTerminal(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WatchedTerminals terminals =
      world.dependencies.terminalRepository as WatchedTerminals;
  final Run run = world.openedRun;
  expect(
    terminals.openTerminals.single.place,
    TerminalPlace.taskFolder(
      runnerId: run.steps.single.runner!,
      runId: run.id,
    ),
  );
  expect(find.byType(TerminalPanel), findsOneWidget);
  expect(find.byType(ConversationView), findsOneWidget);
}

Future<void> _checkOpenedWindow(
  TaskWindowUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final (RunId runId, String title) = world.windowOpener.openedRuns.single;
  expect(runId, world.openedRun.id);
  expect(title, contains(world.openedTitle));
}

const List<TaskWindowUiStep> taskWindowPageSteps = <TaskWindowUiStep>[
  TaskWindowUiStep(
    pattern: 'an agent works on the task {string}',
    handler: _saveWorkedTask,
  ),
  TaskWindowUiStep(
    pattern: 'the user opens the task {string}',
    handler: _openTask,
  ),
  TaskWindowUiStep(
    pattern: 'the user has the task {string} open',
    handler: _openTask,
  ),
  TaskWindowUiStep(
    pattern: 'the page shows the chat with its agent',
    handler: _checkAgentChat,
  ),
  TaskWindowUiStep(
    pattern: 'the page shows no list of steps beside the chat',
    handler: _checkNoStepList,
  ),
  TaskWindowUiStep(
    pattern: 'the chat of {string} is longer than the window',
    handler: _writeLongChat,
  ),
  TaskWindowUiStep(
    pattern: 'the newest message of the chat is in view',
    handler: _checkNewestInView,
  ),
  TaskWindowUiStep(
    pattern: 'the workflow of {string} has the agents {string} and {string}',
    handler: _saveTwoAgentWorkflow,
  ),
  TaskWindowUiStep(
    pattern: 'the user chooses {string} in the message box of {string}',
    handler: _chooseAgent,
  ),
  TaskWindowUiStep(
    pattern: 'the page shows the chat with {string}',
    handler: _checkChatWith,
  ),
  TaskWindowUiStep(
    pattern: 'the agent {string} of {string} is the one at work',
    handler: _checkWorkingAgent,
  ),
  TaskWindowUiStep(
    pattern: 'the message box says that {string} reads the message',
    handler: _checkMessageReader,
  ),
  TaskWindowUiStep(
    pattern: 'the user presses the {string} icon on its page',
    handler: _pressIcon,
  ),
  TaskWindowUiStep(
    pattern: 'the app opens the files of its branch',
    handler: _checkOpenedFiles,
  ),
  TaskWindowUiStep(
    pattern: 'the app opens a terminal in its folder beside the chat',
    handler: _checkOpenedTerminal,
  ),
  TaskWindowUiStep(
    pattern: 'the app opens the task in a window of its own',
    handler: _checkOpenedWindow,
  ),
];
