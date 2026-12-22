import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/screens/tasks/tasks_screen.dart';

import '../../support/item_menus.dart';
import '../../support/random_inputs.dart';
import 'opened_random_tasks_pages.dart';
import 'random_listed_tasks.dart';

const String startNowTaskLabel = 'Start now';

typedef WaitingTaskPick = ({OpenedTasksPage opened, Task task});

bool isTaskWaitingToStart(TasksScene scene, Task task) {
  final Run? latest = findLatestRun(scene, task);
  return latest == null || task.status == TaskStatus.toDo;
}

Finder findTaskTitle(Task task) {
  return find.descendant(
    of: find.byType(TasksScreen),
    matching: find.text(task.title),
  );
}

List<Task> listWaitingTasks(TasksScene scene) {
  return <Task>[
    for (final Task task in scene.tasks.listTasks())
      if (isTaskWaitingToStart(scene, task)) task,
  ];
}

Future<WaitingTaskPick?> openTasksAndPickWaiting(
  WidgetTester tester,
  Random random,
) async {
  final OpenedTasksPage opened = await openRandomTasksPage(tester, random);
  final List<Task> waiting = listWaitingTasks(opened.scene);
  if (waiting.isEmpty) {
    return null;
  }
  final Task task = pickOne(random, waiting);
  return (opened: opened, task: task);
}

Future<WaitingTaskPick?> startRandomWaitingTask(
  WidgetTester tester,
  Random random,
) async {
  final WaitingTaskPick? picked = await openTasksAndPickWaiting(
    tester,
    random,
  );
  if (picked == null) {
    return null;
  }
  await chooseOnTask(tester, picked.task, startNowTaskLabel);
  return picked;
}

Future<void> chooseOnTask(WidgetTester tester, Task task, String label) async {
  await rightClick(tester, findTaskTitle(task));
  await chooseMenuEntry(tester, label);
}
