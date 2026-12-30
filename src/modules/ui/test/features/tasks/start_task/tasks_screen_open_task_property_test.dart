import 'dart:math';

import 'package:agent_orchestration/features/tasks/start_task/task_ready_screen.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'opened_random_tasks_pages.dart';
import 'random_listed_tasks.dart';
import 'tasks_screen_scene.dart';

void main() {
  testWidgets('test_tasks_screen_find_task_page_property_'
      'tasks_without_runs_open_their_page', (WidgetTester tester) async {
    final Random random = seededRandom(116307);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedTasksPage opened = await openRandomTasksPage(tester, random);
      final AppNavigation navigation = opened.navigation;
      final List<Task> listed = opened.scene.tasks.listTasks();
      if (listed.isEmpty) {
        continue;
      }
      final Task task = pickOne(random, listed);

      await tapTaskTitle(tester, task.title);

      final Run? latest = findLatestRun(opened.scene, task);
      if (latest == null) {
        expect(navigation.currentRoute, TaskDetailRoute(task.id));
      }
    }
  });

  testWidgets('test_tasks_screen_find_task_page_property_'
      'started_tasks_open_the_latest_run', (WidgetTester tester) async {
    final Random random = seededRandom(116308);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedTasksPage opened = await openRandomTasksPage(tester, random);
      final AppNavigation navigation = opened.navigation;

      for (final TaskRow row in readTaskRows(tester)) {
        final Task task = row.listed.task;
        final Run? latest = findLatestRun(opened.scene, task);
        final List<AppRoute> before = navigation.routes;
        row.onOpened();
        final AppRoute expected =
            latest == null || task.status == TaskStatus.toDo
            ? TaskDetailRoute(task.id)
            : TaskRunRoute(latest.id);
        expect(navigation.currentRoute, expected);
        navigation.returnTo(before.last);
      }
    }
  });

  testWidgets('test_tasks_screen_find_task_page_property_'
      'to_do_tasks_open_their_page', (WidgetTester tester) async {
    final Random random = seededRandom(116309);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedTasksPage opened = await openRandomTasksPage(tester, random);
      final AppNavigation navigation = opened.navigation;
      final List<Task> toDo = <Task>[
        for (final Task task in opened.scene.tasks.listTasks())
          if (task.status == TaskStatus.toDo) task,
      ];
      if (toDo.isEmpty) {
        continue;
      }
      final Task task = pickOne(random, toDo);

      await tapTaskTitle(tester, task.title);

      expect(navigation.currentRoute, TaskDetailRoute(task.id));
      expect(find.byType(TaskReadyScreen), findsOneWidget);
    }
  });
}
