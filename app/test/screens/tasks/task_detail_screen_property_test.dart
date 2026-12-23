import 'dart:math';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/tasks/task_detail_screen.dart';
import 'package:agent_orchestration/screens/workflows/workflow_quick_start.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../support/back_link_steps.dart';
import '../support/random_width_routes.dart';
import '../support/refused_action_properties.dart';
import 'random_listed_tasks.dart';
import 'tasks_screen_scene.dart';

typedef _OpenedTask = ({
  TasksScene scene,
  Task task,
  AppNavigation navigation,
});

TasksScene _buildSceneWithListedTasks(Random random) {
  while (true) {
    final TasksScene scene = buildTasksScene(random, leastTaskCount: 1);
    if (scene.tasks.listTasks().isNotEmpty) {
      return scene;
    }
  }
}

Future<_OpenedTask> _openRandomTask(WidgetTester tester, Random random) async {
  final TasksScene scene = _buildSceneWithListedTasks(random);
  final Task task = pickOne(random, scene.tasks.listTasks());
  final AppNavigation navigation = await openRouteAtRandomWidth(
    tester,
    random: random,
    sectionRoute: tasksRoute,
    openedRoute: TaskDetailRoute(task.id),
    dependencies: scene.dependencies,
  );
  return (scene: scene, task: task, navigation: navigation);
}

void main() {
  testWidgets('test_task_detail_screen_property_back_link_returns_to_tasks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openRandomTask(tester, random);

      await tapBackLink(tester);

      expect(opened.navigation.routes, const <AppRoute>[tasksRoute]);
    }
  });

  testWidgets('test_task_detail_screen_property_opens_the_latest_run', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(116402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openRandomTask(tester, random);
      final Run? latest = findLatestRun(opened.scene, opened.task);
      if (latest == null) {
        expect(find.text(openLastRunLabel), findsNothing);
        continue;
      }

      await tapButtonLabelled(tester, openLastRunLabel);

      expect(opened.navigation.currentRoute, TaskRunRoute(latest.id));
    }
  });

  testWidgets('test_task_detail_screen_property_start_shows_the_new_run_or_'
      'why_not', (WidgetTester tester) async {
    final Random random = seededRandom(116403);
    int startCount = 0;

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openRandomTask(tester, random);
      final Task task = opened.task;
      final int runCountBefore = opened.scene.tasks.listRuns(task.id).length;

      await tapButtonLabelled(tester, startNowLabel);

      final List<Run> runs = opened.scene.tasks.listRuns(task.id);
      final Finder refusal = find.text(describeRefusalTitle(startNowLabel));
      if (runs.length == runCountBefore) {
        expect(refusal, findsOneWidget);
        expect(opened.navigation.currentRoute, TaskDetailRoute(task.id));
        continue;
      }
      startCount += 1;
      expect(refusal, findsNothing);
      expect(runs.length, runCountBefore + 1);
      expect(
        opened.navigation.currentRoute,
        TaskRunRoute(findLatestRun(opened.scene, task)!.id),
      );
    }
    expect(startCount, isPositive);
  });
}
