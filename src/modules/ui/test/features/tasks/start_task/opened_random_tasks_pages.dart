import 'dart:math';

import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import 'random_listed_tasks.dart';
import 'tasks_screen_scene.dart';

typedef OpenedTasksPage = ({TasksScene scene, AppNavigation navigation});

Future<OpenedTasksPage> openRandomTasksPage(
  WidgetTester tester,
  Random random,
) async {
  final TasksScene scene = buildTasksScene(random, leastTaskCount: 1);
  final AppNavigation navigation = await openTasksPage(
    tester,
    random: random,
    dependencies: scene.dependencies,
  );
  return (scene: scene, navigation: navigation);
}
