import 'package:agent_orchestration/screens/devices/workspace_devices_section.dart';
import 'package:agent_orchestration/screens/tasks/task_row.dart';
import 'package:agent_orchestration/screens/tasks/tasks_screen.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/lists/stacked_list_row.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'gherkin/tag_selection.dart';
import 'runners_ui_dependencies.dart';
import 'runners_ui_world.dart';

typedef RunnersUiStep = StepDefinition<RunnersUiWorld>;

const String _offlineLabel = 'Offline';

Scenario findRunnersUiScenario(String scenarioName) {
  final Feature feature = loadRequirementFeature(runnersFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    if (scenario.name == scenarioName) {
      return scenario;
    }
  }
  throw StateError('$runnersFeatureFile has no $uiTag "$scenarioName"');
}

List<RunnersUiStep> listRunnersUiSteps() {
  return const <RunnersUiStep>[
    RunnersUiStep(
      pattern: 'the runners {string} and {string} are paired',
      handler: _pairTwoRunners,
    ),
    RunnersUiStep(
      pattern: '{string} runs {string} and {string} runs {string}',
      handler: _runTwoTasks,
    ),
    RunnersUiStep(
      pattern: '{string} runs the task {string}',
      handler: _runOneTask,
    ),
    RunnersUiStep(pattern: '{string} dies', handler: _loseRunner),
    RunnersUiStep(
      pattern: 'the user opens the runners screen',
      handler: _openRunnersScreen,
    ),
    RunnersUiStep(
      pattern: 'the user opens the tasks screen',
      handler: _openTasksScreen,
    ),
    RunnersUiStep(
      pattern: 'the runners screen lists {string} and {string}',
      handler: _checkRunnersListed,
    ),
    RunnersUiStep(
      pattern: 'the runners screen shows {string} as offline',
      handler: _checkRunnerShownOffline,
    ),
    RunnersUiStep(
      pattern: '{string} shows it runs on {string}',
      handler: _checkTaskShowsRunner,
    ),
    RunnersUiStep(
      pattern: 'the task {string} shows it runs on {string}',
      handler: _checkTaskOnTasksScreenShowsRunner,
    ),
  ];
}

Future<void> _pairTwoRunners(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.ensureRunnerPaired(captures.texts[0]);
  world.ensureRunnerPaired(captures.texts[1]);
}

Future<void> _runTwoTasks(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.runTask(taskTitle: captures.texts[1], runnerName: captures.texts[0]);
  world.runTask(taskTitle: captures.texts[3], runnerName: captures.texts[2]);
}

Future<void> _runOneTask(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.runTask(taskTitle: captures.texts[1], runnerName: captures.texts[0]);
}

Future<void> _loseRunner(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.reportRunnerDeath(captures.texts[0]);
}

Future<void> _openRunnersScreen(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  return _openSection(world, AppSection.devices);
}

Future<void> _openTasksScreen(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  return _openSection(world, AppSection.tasks);
}

Future<void> _checkRunnersListed(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String runnerName in captures.texts) {
    expect(_findRunnerRow(runnerName), findsOneWidget, reason: runnerName);
  }
}

Future<void> _checkRunnerShownOffline(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _openSection(world, AppSection.devices);

  final Finder offlineLabel = find.descendant(
    of: _findRunnerRow(captures.texts[0]),
    matching: find.text(_offlineLabel),
  );
  expect(offlineLabel, findsOneWidget);
}

Future<void> _checkTaskShowsRunner(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder runnerName = find.descendant(
    of: _findTaskRow(captures.texts[0]),
    matching: find.textContaining(captures.texts[1]),
  );
  expect(runnerName, findsWidgets);
}

Future<void> _checkTaskOnTasksScreenShowsRunner(
  RunnersUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _openSection(world, AppSection.tasks);
  await _checkTaskShowsRunner(world, captures, table);
}

Future<void> _openSection(RunnersUiWorld world, AppSection section) async {
  await world.tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    world.tester,
    size: phoneSize,
    route: SectionRoute(section),
    dependencies: buildRunnersUiDependencies(
      runners: world.pairedRunners,
      tasks: world.runningTasks,
    ),
  );
}

Finder _findRunnerRow(String runnerName) {
  final Finder shownName = find.descendant(
    of: find.byType(WorkspaceDevicesSection),
    matching: find.text(runnerName),
  );
  return find.ancestor(of: shownName, matching: find.byType(StackedListRow));
}

Finder _findTaskRow(String taskTitle) {
  final Finder shownTitle = find.descendant(
    of: find.byType(TasksScreen),
    matching: find.text(taskTitle),
  );
  return find.ancestor(of: shownTitle, matching: find.byType(TaskRow));
}
