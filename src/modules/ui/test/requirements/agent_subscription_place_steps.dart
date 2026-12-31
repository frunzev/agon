import 'package:agent_orchestration/features/agents/connect_agent/add_agent_dialog.dart';
import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/features/agents/connect_agent/login_terminal_panel.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_agent.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import 'agent_choice_ui_dependencies.dart';
import 'agent_settings_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'main_agent_ui_world.dart';

const List<MainAgentUiStep> agentSubscriptionPlaceSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: '{string} is added on this computer',
    handler: _addOneHere,
  ),
  MainAgentUiStep(
    pattern: 'the user starts to add {string}',
    handler: _startToAdd,
  ),
  MainAgentUiStep(
    pattern: 'the user starts to add {string} and cancels the login',
    handler: _cancelAdding,
  ),
  MainAgentUiStep(pattern: '{string} is not listed', handler: _checkNotListed),
  MainAgentUiStep(
    pattern: 'the open login is named {string}',
    handler: _checkLoginName,
  ),
  MainAgentUiStep(
    pattern: 'a task for {string} and a task for {string}',
    handler: _saveTasks,
  ),
  MainAgentUiStep(pattern: 'the user opens the tasks', handler: _openTasks),
  MainAgentUiStep(
    pattern: 'the task for {string} names {string}',
    handler: _checkTaskNames,
  ),
  MainAgentUiStep(
    pattern: 'the task for {string} does not name {string}',
    handler: _checkTaskDoesNotName,
  ),
  MainAgentUiStep(
    pattern: 'the user opens the page of this computer',
    handler: _openThisComputer,
  ),
  MainAgentUiStep(
    pattern: '{string} shows its own login',
    handler: _checkOwnLogin,
  ),
];

Future<void> _addOneHere(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentSubscription added = findSubscriptionNamed(captures.texts.single);
  await addThroughSettings(
    world,
    await openSettingsWithoutLogins(world),
    added,
  );
}

Future<void> _startToAdd(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await startToAddThroughSettings(
    world,
    findSubscriptionNamed(captures.texts.single),
  );
}

Future<void> _cancelAdding(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _startToAdd(world, captures, table);
  await tapVisible(
    world.tester,
    find.descendant(
      of: find.byType(LoginTerminalPanel),
      matching: find.text(closeLabel),
    ),
  );
  await pumpFrames(world.tester);
  expect(find.byType(AddAgentDialog), findsNothing);
}

Future<void> _checkNotListed(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.text(captures.texts.single), findsNothing);
}

Future<void> _checkLoginName(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder namedScreen = find.byWidgetPredicate(
    (Widget widget) =>
        widget is Semantics &&
        widget.properties.label == captures.texts.single,
  );
  expect(
    find.descendant(
      of: find.byType(LoginTerminalPanel),
      matching: namedScreen,
    ),
    findsOneWidget,
  );
}

String _titleTaskFor(AgentSubscription subscription) {
  return 'Work ${subscription.number}';
}

Future<void> _saveTasks(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<Task> tasks = <Task>[];
  for (final String name in captures.texts) {
    final AgentSubscription subscription = findSubscriptionNamed(name);
    tasks.add(
      buildLiveTask(
        title: _titleTaskFor(subscription),
        status: TaskStatus.toDo,
        agent: subscription.agent,
        subscriptionNumber: subscription.number,
      ),
    );
  }
  final LiveTasks live = LiveTasks(world.dependencies);
  world.replaceDependencies(live.install(tasks: tasks, runs: const <Run>[]));
}

Future<void> _openTasks(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(const SectionRoute(AppSection.tasks));
}

Finder _findNameInTask(String taskAgentName, String shownName) {
  final String title = _titleTaskFor(findSubscriptionNamed(taskAgentName));
  final Finder row = find.byWidgetPredicate(
    (Widget widget) => widget is TaskRow && widget.listed.task.title == title,
  );
  final Finder agentLabel = find.descendant(
    of: row,
    matching: find.byType(TaskAgentLabel),
  );
  expect(agentLabel, findsOneWidget);
  return find.descendant(
    of: agentLabel,
    matching: find.textContaining(shownName),
  );
}

Future<void> _checkTaskNames(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String taskAgentName, String shownName] = captures.texts;
  expect(_findNameInTask(taskAgentName, shownName), findsOneWidget);
}

Future<void> _checkTaskDoesNotName(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String taskAgentName, String shownName] = captures.texts;
  expect(_findNameInTask(taskAgentName, shownName), findsNothing);
}

Future<void> _openThisComputer(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DeviceId thisDeviceId = world.dependencies.deviceRepository
      .currentDevice()
      .id;
  await world.openAppIfClosed();
  world.navigation.openRoute(RunnerDetailRoute(thisDeviceId));
  await pumpFrames(world.tester);
}

Future<void> _checkOwnLogin(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentSubscription shown = findSubscriptionNamed(captures.texts.single);
  final String title = describeAgentLoginTitle(
    subscription: shown,
    place: AgentPlace.localProcess,
  );
  final Finder section = find.byWidgetPredicate(
    (Widget widget) => widget is PageSection && widget.title == title,
  );
  expect(title, startsWith('${shown.label} '));
  expect(section, findsOneWidget);
  expect(
    find.descendant(of: section, matching: find.text(loggedInText)),
    findsOneWidget,
  );
  expect(
    find.descendant(
      of: section,
      matching: find.text('Agents here use your ${shown.label} login.'),
    ),
    findsOneWidget,
  );
}
