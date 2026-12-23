import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/tasks/tasks_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/item_menus.dart';
import '../../support/random_inputs.dart';
import 'opened_random_tasks_pages.dart';
import 'opened_task_menus.dart';
import 'random_listed_tasks.dart';
import 'tasks_screen_scene.dart';

const List<String> _waitingTaskLabels = <String>['Start now'];
const List<String> _startedTaskLabels = <String>[];

List<String> _expectedLabels(TasksScene scene, Task task) {
  if (isTaskWaitingToStart(scene, task)) {
    return _waitingTaskLabels;
  }
  return _startedTaskLabels;
}

Map<TaskId, int> _countRuns(TasksScene scene) {
  return <TaskId, int>{
    for (final Task task in scene.tasks.listTasks())
      task.id: scene.tasks.listRuns(task.id).length,
  };
}

void main() {
  testWidgets(
    'test_tasks_screen_list_task_actions_property_offers_what_each_task_'
    'allows',
    (WidgetTester tester) async {
      final Random random = seededRandom(97101);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final OpenedTasksPage opened = await openRandomTasksPage(
          tester,
          random,
        );

        for (final Task task in opened.scene.tasks.listTasks()) {
          final ListRowData row = findListedRow(
            tester,
            screen: find.byType(TasksScreen),
            key: ValueKey<TaskId>(task.id),
          );
          expect(
            readActionLabels(row),
            _expectedLabels(opened.scene, task),
            reason: '${task.status}',
          );
        }
      }
    },
  );

  testWidgets(
    'test_tasks_screen_start_task_property_runs_that_task_or_explains_why',
    (WidgetTester tester) async {
      final Random random = seededRandom(97104);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final WaitingTaskPick? picked = await startRandomWaitingTask(
          tester,
          random,
        );
        if (picked == null) {
          continue;
        }

        final AppRoute route = picked.opened.navigation.currentRoute;
        if (route is TaskRunRoute) {
          final Run started = picked.opened.scene.tasks.findRun(route.runId);
          expect(started.taskId, picked.task.id);
          expect(isRunActive(started), isTrue);
        } else {
          expect(route, tasksRoute);
          expect(find.byType(ActionRefusalDialog), findsOneWidget);
        }
      }
    },
  );

  testWidgets(
    'test_tasks_screen_start_task_property_only_the_chosen_task_gains_a_run',
    (WidgetTester tester) async {
      final Random random = seededRandom(97105);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final WaitingTaskPick? picked = await openTasksAndPickWaiting(
          tester,
          random,
        );
        if (picked == null) {
          continue;
        }
        final OpenedTasksPage opened = picked.opened;
        final Task task = picked.task;
        final Map<TaskId, int> runsBefore = _countRuns(opened.scene);

        await chooseOnTask(tester, task, startNowTaskLabel);

        final bool started = opened.navigation.currentRoute is TaskRunRoute;
        final Map<TaskId, int> runsAfter = _countRuns(opened.scene);
        for (final TaskId taskId in runsBefore.keys) {
          final bool gainsRun = started && taskId == task.id;
          expect(runsAfter[taskId], runsBefore[taskId]! + (gainsRun ? 1 : 0));
        }
      }
    },
  );

  testWidgets('test_tasks_screen_start_task_property_a_started_task_offers_no_'
      'second_start', (WidgetTester tester) async {
    final Random random = seededRandom(97106);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WaitingTaskPick? picked = await startRandomWaitingTask(
        tester,
        random,
      );
      if (picked == null) {
        continue;
      }
      final AppNavigation navigation = picked.opened.navigation;
      if (navigation.currentRoute is! TaskRunRoute) {
        continue;
      }
      navigation.returnTo(tasksRoute);
      await pumpFrames(tester);

      final ListRowData row = findListedRow(
        tester,
        screen: find.byType(TasksScreen),
        key: ValueKey<TaskId>(picked.task.id),
      );
      expect(readActionLabels(row), _startedTaskLabels);
    }
  });
}
