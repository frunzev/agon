import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';

import 'random_listed_tasks.dart';
import 'tasks_screen_scene.dart';

typedef OpenedTasksPage = ({TasksScene scene, AppNavigation navigation});

typedef ShownTaskRow = ({ListRowData row, Task task});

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

List<ShownTaskRow> pairShownTaskRows(WidgetTester tester, TasksScene scene) {
  final List<ListRowData> rows = readTaskRows(tester);
  final List<Task> listed = scene.tasks.listTasks();

  final List<ShownTaskRow> shownRows = <ShownTaskRow>[];
  for (int index = 0; index < rows.length; index += 1) {
    shownRows.add((row: rows[index], task: listed[index]));
  }
  return shownRows;
}
