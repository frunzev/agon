import 'package:agent_orchestration/features/projects/browse_files/file_tree_view.dart';
import 'package:agent_orchestration/features/projects/browse_files/project_files_screen.dart';
import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_file_panel.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/chat_composer_harness.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'numbered_file_lines.dart';
import 'project_files_ui_steps.dart';
import 'project_files_ui_world.dart';

const String _taskProject = 'api';
const String _taskBranch = 'fix-login';
const String _taskFile = 'src/login.rs';

Future<void> _saveWorkedTask(ProjectFilesUiWorld world, String title) async {
  const List<String> paths = <String>[_taskFile];
  await world.addProjectWithFiles(_taskProject, paths);
  await world.addProjectWithFiles(_taskProject, paths, branch: _taskBranch);

  final Task task = await world.addTask(title, _taskProject);
  world.addRunOnBranch(task, _taskBranch);
}

Future<void> _openOwnWindow(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _saveWorkedTask(world, captures.texts.single);
  await world.openTaskInOwnWindow(captures.texts.single);
}

Future<void> _tapInWindow(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapVisible(world.tester, find.byTooltip(captures.texts.single));
  await pumpFrames(world.tester);
}

Future<void> _checkWindowFiles(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final ProjectFilesScreen page = world.tester.widget(
    find.byType(ProjectFilesScreen),
  );
  expect(
    page.route.projectId,
    await world.projects.findOrAddProject(captures.texts.single),
  );
  expect(find.byType(FileTreeRow), findsWidgets);
}

Future<void> _checkGoingBack(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.tap(find.byType(BackLinkButton));
  await pumpFrames(world.tester);

  expect(find.byType(ProjectFilesScreen), findsNothing);
  expect(find.byType(ConversationView), findsOneWidget);
  expect(find.text(captures.texts.single), findsWidgets);
}

Future<void> _openChat(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await _saveWorkedTask(world, captures.texts.single);
  await world.openTask(captures.texts.single);
  expect(find.byType(TaskFilePanel), findsNothing);
}

Future<void> _askForFile(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String message = captures.texts.single;
  expect(message, contains(_taskFile));
  await world.tester.enterText(findComposerField(), message);
  await world.tester.pump();
  await tapSendButton(world.tester);
  await world.letAgentOpenFile(
    world.taskTitles.single,
    '$_taskProject/$_taskFile',
  );
}

Future<void> _checkSidePanel(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder panel = find.byType(TaskFilePanel);
  expect(
    find.descendant(of: panel, matching: find.text(captures.texts.single)),
    findsOneWidget,
  );
  expect(
    find.descendant(of: panel, matching: findCodeLine(shownFileText)),
    findsOneWidget,
  );
}

Future<void> _checkChatBesidePanel(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect chat = world.tester.getRect(find.byType(ConversationView));
  final Rect panel = world.tester.getRect(find.byType(TaskFilePanel));
  expect(chat.width, greaterThan(0));
  expect(chat.right, lessThanOrEqualTo(panel.left));
}

const List<ProjectFilesUiStep> projectFilesTaskSteps = <ProjectFilesUiStep>[
  ProjectFilesUiStep(
    pattern: 'the user has the task {string} open in its own window',
    handler: _openOwnWindow,
  ),
  ProjectFilesUiStep(
    pattern: 'the user taps {string} in that window',
    handler: _tapInWindow,
  ),
  ProjectFilesUiStep(
    pattern: 'the window shows the files of {string}',
    handler: _checkWindowFiles,
  ),
  ProjectFilesUiStep(
    pattern: 'going back shows the task {string} again',
    handler: _checkGoingBack,
  ),
  ProjectFilesUiStep(
    pattern: 'the user chats with the agent of the task {string}',
    handler: _openChat,
  ),
  ProjectFilesUiStep(
    pattern: 'the user writes {string}',
    handler: _askForFile,
  ),
  ProjectFilesUiStep(
    pattern: '{string} opens in a side panel of the same window',
    handler: _checkSidePanel,
  ),
  ProjectFilesUiStep(
    pattern: 'the rest of the window still shows the chat',
    handler: _checkChatBesidePanel,
  ),
];
