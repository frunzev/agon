import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/features/tasks/start_task/agon_task_search_bar.dart';
import 'package:agent_orchestration/features/tasks/start_task/tasks_screen.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'live_task_world.dart';
import 'page_ui_steps.dart';
import 'tasks_beside_agon_steps.dart';
import 'tasks_order_ui_steps.dart';
import 'tasks_page_ui_steps.dart';
import 'tasks_ui_world.dart';

typedef TasksUiStep = StepDefinition<TasksUiWorld>;

StepHandler<TasksUiWorld> _saveTaskThat(String state) {
  return (TasksUiWorld world, StepCaptures captures, DataTable table) async {
    world.addTask(captures.texts.single, state);
  };
}

Future<void> _openTasks(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTasks();
}

Future<void> _checkListedUnder(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await pumpFrames(world.tester);
  final [String title, String group] = captures.texts;
  expect(world.listGroupTitles(group), contains(title));
}

Future<void> _checkOnlyGroup(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.listGroups(), captures.texts);
}

Future<void> _seeUnderRunning(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addTask(captures.texts.first, 'is worked on by an agent');
  await world.openTasks();
  await _checkListedUnder(world, captures, table);
}

Future<void> _askForApproval(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.live.approvals.raiseApproval(buildLiveApproval(captures.texts.single));
}

Future<void> _checkNoSearch(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(AgonTaskSearchBar), findsNothing);
}

Future<void> _checkNoSearchBox(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.descendant(
      of: find.byType(TasksScreen),
      matching: find.byType(EditableText),
    ),
    findsNothing,
  );
}

Future<void> _saveBothTasks(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String title in captures.texts) {
    world.addTask(title, 'has not started');
  }
  await world.openTasks();
}

Future<void> _searchTasks(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  if (world.tasks.isEmpty) {
    world.addTask('Ship ${captures.texts.single}', 'has not started');
    world.addTask('Write docs', 'has not started');
    await world.openTasks();
  }
  await world.letAgonShow(<String, Object?>{
    'command': searchTasksCommand,
    'text': captures.texts.single,
  });
}

Future<void> _checkSearchBar(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    find.descendant(
      of: find.byType(AgonTaskSearchBar),
      matching: find.text(captures.texts.single),
    ),
    findsOneWidget,
  );
}

Future<void> _checkFoundTasks(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String found, String leftOut] = captures.texts;
  expect(world.listShownTitles(), contains(found));
  expect(world.listShownTitles(), isNot(contains(leftOut)));
}

Future<void> _closeSearch(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(find.byTooltip(showAllTasksLabel));
  await pumpFrames(world.tester);
}

Future<void> _checkEveryTask(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(AgonTaskSearchBar), findsNothing);
  expect(
    world.listShownTitles(),
    unorderedEquals(<String>[for (final Task task in world.tasks) task.title]),
  );
}

Future<void> _saveInProject(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String projectName] = captures.texts;
  final Project project = await world.live.base.projectRepository
      .createProject(
        ProjectDraft(
          workspaceId: world.live.base.workspaceRepository
              .currentWorkspace()
              .id,
          name: projectName,
          repositories: const <Repository>[],
          approvalPolicy: null,
        ),
      );
  world.tasks.add(
    buildLiveTask(
      title: title,
      status: TaskStatus.toDo,
      projectId: project.id,
    ),
  );
}

Future<void> _groupByProject(
  TasksUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openTasks();
  await world.letAgonShow(const <String, Object?>{
    'command': groupTasksByProjectCommand,
  });
}

List<TasksUiStep> listTasksSteps() {
  return <TasksUiStep>[
    ...tasksBesideAgonSteps,
    ...tasksOrderSteps,
    ...tasksPageSteps,
    ...listPressSteps<TasksUiWorld>(),
    for (final String state in scenarioTaskStates.keys)
      TasksUiStep(
        pattern: 'the task {string} $state',
        handler: _saveTaskThat(state),
      ),
    TasksUiStep(
      pattern: 'only the task {string} exists and it is done',
      handler: _saveTaskThat('is done'),
    ),
    const TasksUiStep(
      pattern: 'the user opens the tasks',
      handler: _openTasks,
    ),
    const TasksUiStep(
      pattern: '{string} is listed under {string}',
      handler: _checkListedUnder,
    ),
    const TasksUiStep(
      pattern: 'the list shows only the group {string}',
      handler: _checkOnlyGroup,
    ),
    const TasksUiStep(
      pattern: 'the user sees {string} under {string}',
      handler: _seeUnderRunning,
    ),
    const TasksUiStep(
      pattern: 'the agent of {string} asks for an approval',
      handler: _askForApproval,
    ),
    const TasksUiStep(
      pattern: 'Agon is not searching',
      handler: _checkNoSearch,
    ),
    const TasksUiStep(
      pattern: 'the page shows no search box',
      handler: _checkNoSearchBox,
    ),
    const TasksUiStep(
      pattern: 'the tasks {string} and {string} exist',
      handler: _saveBothTasks,
    ),
    const TasksUiStep(
      pattern: 'Agon searches the tasks for {string}',
      handler: _searchTasks,
    ),
    const TasksUiStep(
      pattern: 'the page shows a search bar with {string}',
      handler: _checkSearchBar,
    ),
    const TasksUiStep(
      pattern: 'the list shows {string} and not {string}',
      handler: _checkFoundTasks,
    ),
    const TasksUiStep(
      pattern: 'the user closes the search bar',
      handler: _closeSearch,
    ),
    const TasksUiStep(
      pattern: 'the list shows every task again',
      handler: _checkEveryTask,
    ),
    const TasksUiStep(
      pattern: 'the task {string} is in the project {string}',
      handler: _saveInProject,
    ),
    const TasksUiStep(
      pattern: 'Agon groups the tasks by project',
      handler: _groupByProject,
    ),
  ];
}
