import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_moments.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'tasks_ui_world.dart';

const List<StepDefinition<TasksUiWorld>> tasksOrderSteps =
    <StepDefinition<TasksUiWorld>>[
      StepDefinition<TasksUiWorld>(
        pattern: 'the task {string} is a day older than the task {string}',
        handler: _saveOlderAndNewer,
      ),
      StepDefinition<TasksUiWorld>(
        pattern: '{string} stands above {string}',
        handler: _checkOrder,
      ),
    ];

Future<void> _saveOlderAndNewer(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String olderTitle, String newerTitle] = captures.texts;
  final Task older = buildLiveTask(
    title: olderTitle,
    status: TaskStatus.toDo,
    createdAt: galleryDaysAgo(1),
  );
  final Task newer = buildLiveTask(title: newerTitle, status: TaskStatus.toDo);
  world.tasks.addAll(<Task>[older, newer]);
}

Future<void> _checkOrder(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.listShownTitles(), captures.texts);
}
