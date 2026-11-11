import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/shared/delete_confirmation_dialog.dart';
import 'package:agent_orchestration/screens/tasks/tasks_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';

import '../../support/app_harness.dart';
import '../../support/item_menus.dart';
import '../../support/random_inputs.dart';
import '../shared/support/deletion_review_harness.dart';
import 'random_listed_tasks.dart';
import 'tasks_screen_scene.dart';

const List<String> _waitingTaskLabels = <String>[
  'Edit',
  'Start now',
  'Delete',
];
const List<String> _startedTaskLabels = <String>['Open', 'Delete'];
const String _startNowLabel = 'Start now';
const String _deleteLabel = 'Delete';
const String _confirmDeleteLabel = 'Delete task';

typedef _OpenedTasks = ({TasksScene scene, AppNavigation navigation});

bool _isWaitingToStart(TasksScene scene, Task task) {
  final Run? latest = findLatestRun(scene, task);
  return latest == null || task.status == TaskStatus.toDo;
}

List<String> _expectedLabels(TasksScene scene, Task task) {
  if (_isWaitingToStart(scene, task)) {
    return _waitingTaskLabels;
  }
  return _startedTaskLabels;
}

AppRoute _expectedOpening(TasksScene scene, Task task) {
  final Run? latest = findLatestRun(scene, task);
  if (latest == null || task.status == TaskStatus.toDo) {
    return EditTaskRoute(task.id);
  }
  return TaskRunRoute(latest.id);
}

Finder _findTaskTitle(Task task) {
  return find.descendant(
    of: find.byType(TasksScreen),
    matching: find.text(task.title),
  );
}

Future<_OpenedTasks> _openTasks(WidgetTester tester, Random random) async {
  final TasksScene scene = buildTasksScene(random, leastTaskCount: 1);
  final AppNavigation navigation = await openTasksPage(
    tester,
    random: random,
    dependencies: scene.dependencies,
  );
  return (scene: scene, navigation: navigation);
}

List<Task> _listWaitingTasks(TasksScene scene) {
  return <Task>[
    for (final Task task in scene.tasks.listTasks())
      if (_isWaitingToStart(scene, task)) task,
  ];
}

Map<TaskId, int> _countRuns(TasksScene scene) {
  return <TaskId, int>{
    for (final Task task in scene.tasks.listTasks())
      task.id: scene.tasks.listRuns(task.id).length,
  };
}

List<TaskId> _listTaskIds(TasksScene scene) {
  return <TaskId>[for (final Task task in scene.tasks.listTasks()) task.id];
}

Future<void> _chooseOnTask(
  WidgetTester tester,
  Task task,
  String label,
) async {
  await rightClick(tester, _findTaskTitle(task));
  await chooseMenuEntry(tester, label);
}

void main() {
  testWidgets(
    'test_tasks_screen_list_task_actions_property_offers_what_each_task_'
    'allows',
    (WidgetTester tester) async {
      final Random random = seededRandom(97101);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _OpenedTasks opened = await _openTasks(tester, random);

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
    'test_tasks_screen_list_task_actions_property_right_click_opens_the_'
    'clicked_task',
    (WidgetTester tester) async {
      final Random random = seededRandom(97102);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _OpenedTasks opened = await _openTasks(tester, random);
        final List<Task> listed = opened.scene.tasks.listTasks();
        if (listed.isEmpty) {
          continue;
        }
        final Task task = pickOne(random, listed);
        final List<String> labels = _expectedLabels(opened.scene, task);

        await rightClick(tester, _findTaskTitle(task));
        expect(readMenuLabels(), labels);
        await chooseMenuEntry(tester, labels.first);

        expect(
          opened.navigation.currentRoute,
          _expectedOpening(opened.scene, task),
        );
      }
    },
  );

  testWidgets(
    'test_tasks_screen_list_task_actions_property_delete_confirms_before_'
    'removing_only_that_task',
    (WidgetTester tester) async {
      final Random random = seededRandom(97103);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _OpenedTasks opened = await _openTasks(tester, random);
        final List<TaskId> idsBefore = _listTaskIds(opened.scene);
        final List<AppRoute> routesBefore = opened.navigation.routes;
        final List<Task> listed = opened.scene.tasks.listTasks();
        if (listed.isEmpty) {
          continue;
        }
        final Task task = pickOne(random, listed);
        final bool isRunning = opened.scene.tasks
            .listRuns(task.id)
            .any(isRunActive);

        await _chooseOnTask(tester, task, _deleteLabel);
        expect(find.text('Delete "${task.title}"?'), findsOneWidget);
        expect(find.byType(DeleteConfirmationDialog), findsOneWidget);
        expect(_listTaskIds(opened.scene), idsBefore);

        await tapAppButton(tester, _confirmDeleteLabel);

        expect(opened.navigation.routes, routesBefore);
        expect(_listTaskIds(opened.scene), <TaskId>[
          for (final TaskId taskId in idsBefore)
            if (taskId != task.id || isRunning) taskId,
        ]);
      }
    },
  );

  testWidgets(
    'test_tasks_screen_start_task_property_runs_that_task_or_explains_why',
    (WidgetTester tester) async {
      final Random random = seededRandom(97104);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _OpenedTasks opened = await _openTasks(tester, random);
        final List<Task> waiting = _listWaitingTasks(opened.scene);
        if (waiting.isEmpty) {
          continue;
        }
        final Task task = pickOne(random, waiting);

        await _chooseOnTask(tester, task, _startNowLabel);

        final AppRoute route = opened.navigation.currentRoute;
        if (route is TaskRunRoute) {
          final Run started = opened.scene.tasks.findRun(route.runId);
          expect(started.taskId, task.id);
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
        final _OpenedTasks opened = await _openTasks(tester, random);
        final List<Task> waiting = _listWaitingTasks(opened.scene);
        if (waiting.isEmpty) {
          continue;
        }
        final Task task = pickOne(random, waiting);
        final Map<TaskId, int> runsBefore = _countRuns(opened.scene);

        await _chooseOnTask(tester, task, _startNowLabel);

        final bool started = opened.navigation.currentRoute is TaskRunRoute;
        final Map<TaskId, int> runsAfter = _countRuns(opened.scene);
        for (final TaskId taskId in runsBefore.keys) {
          final bool gainsRun = started && taskId == task.id;
          expect(runsAfter[taskId], runsBefore[taskId]! + (gainsRun ? 1 : 0));
        }
      }
    },
  );

  testWidgets(
    'test_tasks_screen_start_task_property_a_started_task_offers_open_'
    'afterwards',
    (WidgetTester tester) async {
      final Random random = seededRandom(97106);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final _OpenedTasks opened = await _openTasks(tester, random);
        final List<Task> waiting = _listWaitingTasks(opened.scene);
        if (waiting.isEmpty) {
          continue;
        }
        final Task task = pickOne(random, waiting);

        await _chooseOnTask(tester, task, _startNowLabel);
        if (opened.navigation.currentRoute is! TaskRunRoute) {
          continue;
        }
        opened.navigation.returnTo(tasksRoute);
        await pumpFrames(tester);

        final ListRowData row = findListedRow(
          tester,
          screen: find.byType(TasksScreen),
          key: ValueKey<TaskId>(task.id),
        );
        expect(readActionLabels(row), _startedTaskLabels);
      }
    },
  );
}
