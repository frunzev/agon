import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/message_box_menus.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'tasks_ui_world.dart';

const List<StepDefinition<TasksUiWorld>> tasksPageSteps =
    <StepDefinition<TasksUiWorld>>[
      StepDefinition<TasksUiWorld>(
        pattern: 'the user opens the page of the task {string}',
        handler: _openTask,
      ),
      StepDefinition<TasksUiWorld>(
        pattern: 'the user picks {string} under {string}',
        handler: pickSettingOnPage,
      ),
      StepDefinition<TasksUiWorld>(
        pattern: 'the task keeps {string} under {string}',
        handler: _checkSettingKept,
      ),
      StepDefinition<TasksUiWorld>(
        pattern: 'an agent starts to work on {string}',
        handler: _checkAgentWorks,
      ),
      StepDefinition<TasksUiWorld>(
        pattern: 'no agent works on {string}',
        handler: _checkNobodyWorks,
      ),
    ];

Future<void> _openTask(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openTask(captures.texts.single);

Future<void> pickSettingOnPage(
  PageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String choice, String setting] = captures.texts;
  await pickSetting(world.app.tester, setting: setting, choice: choice);
}

Future<void> _checkSettingKept(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String choice, String setting] = captures.texts;
  await reopenPage(world);
  expect(findFieldText(setting, choice), findsOneWidget);
}

Future<void> _checkAgentWorks(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(isTaskWorkedOn(world, captures.texts.single), isTrue);
}

Future<void> _checkNobodyWorks(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(isTaskWorkedOn(world, captures.texts.single), isFalse);
}

Future<void> pickSetting(
  WidgetTester tester, {
  required String setting,
  required String choice,
}) async {
  await tapVisible(tester, findFieldSelect(setting));
  await pumpFrames(tester);
  await chooseMenuOption(tester, choice);
}

Future<void> reopenPage(TasksUiWorld world) {
  return world.app.openApp(world.app.navigation.currentRoute);
}

bool isTaskWorkedOn(TasksUiWorld world, String title) {
  final TaskRepository taskRepository = world.app.dependencies.taskRepository;
  final Task task = findNamedTask(world.app.dependencies, title);
  return taskRepository.listRuns(task.id).any(isRunActive);
}
