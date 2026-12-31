import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/form_finders.dart';
import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'page_ui_steps.dart';
import 'random_runner_literals.dart';
import 'tasks_beside_agon_steps.dart';
import 'tasks_page_ui_steps.dart';
import 'tasks_ui_steps.dart';
import 'tasks_ui_world.dart';
import 'ui_scenarios.dart';

const int _shortTitleLength = 10;
const int _taskCount = 3;
const int _pickCount = 4;
const Map<String, List<String>> _choices = <String, List<String>>{
  'Effort': <String>['Low', 'Medium', 'High'],
  'Runs on': <String>['Any runner', 'mac-studio', 'office-server'],
  'Where': <String>['In the sandbox', 'On the computer'],
  'Commands and pushes': <String>['Same as project', 'Auto', 'Ask me'],
};

String _randomShortTitle(Random random) {
  final String title = randomTaskTitle(random);
  final int length = min(title.length, _shortTitleLength);
  return title.substring(0, length).trimRight();
}

void main() {
  for (final Scenario scenario in selectUiScenarios(tasksFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<TasksUiWorld>(
        scenario: scenario,
        steps: listTasksSteps(),
        world: TasksUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_task_row_property_short_titles_fit_beside_agon', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1510601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TasksUiWorld world = TasksUiWorld(tester: tester);
      final String title = _randomShortTitle(random);
      world.addTask(title, 'waits for an approval');
      await keepAgonAtRight(world);

      await world.openTasks();

      expect(countTitleLines(world, title), 1);
    }
  });

  testWidgets('test_start_property_only_the_opened_task_is_worked_on', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TasksUiWorld world = TasksUiWorld(tester: tester);
      final List<String> titles = randomDistinctTexts(
        random,
        count: _taskCount,
        generateText: randomTaskTitle,
      );
      for (final String title in titles) {
        world.addTask(title, 'has not started');
      }
      final String openedTitle = pickOne(random, titles);
      await world.openTask(openedTitle);

      await pressOn(tester, findPressable('Start'));

      for (final String title in titles) {
        expect(isTaskWorkedOn(world, title), title == openedTitle);
      }
    }
  });

  testWidgets('test_pick_setting_property_the_last_choice_is_kept', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TasksUiWorld world = TasksUiWorld(tester: tester);
      final String title = randomTaskTitle(random);
      final Map<String, String> pickedChoices = <String, String>{};
      world.addTask(title, 'has not started');
      await world.openTask(title);

      for (int count = 0; count < _pickCount; count += 1) {
        final String setting = pickOne(random, _choices.keys.toList());
        final String choice = pickOne(random, _choices[setting]!);
        await pickSetting(world.tester, setting: setting, choice: choice);
        pickedChoices[setting] = choice;
      }

      await reopenPage(world);
      for (final MapEntry<String, String> picked in pickedChoices.entries) {
        expect(findFieldText(picked.key, picked.value), findsOneWidget);
      }
    }
  });
}
