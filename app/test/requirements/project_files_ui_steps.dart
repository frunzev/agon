import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'project_files_ui_world.dart';
import 'runners_ui_dependencies.dart';

typedef ProjectFilesUiStep = StepDefinition<ProjectFilesUiWorld>;

const Duration _timeSinceSeen = Duration(days: 3);
const String _timeSinceSeenText = '3 days ago';

const List<ProjectFilesUiStep> projectFilesSteps = <ProjectFilesUiStep>[
  ProjectFilesUiStep(
    pattern: 'only the runner {string} has a copy of {string}',
    handler: _saveHolder,
  ),
  ProjectFilesUiStep(
    pattern: 'the project {string} is the folder {string} of this computer',
    handler: _saveFolderOfThisComputer,
  ),
  ProjectFilesUiStep(
    pattern: 'the project {string} is the folder {string} of {string}',
    handler: _saveFolderOfRunner,
  ),
  ProjectFilesUiStep(
    pattern: 'no task of {string} has run yet',
    handler: _checkNoTaskRan,
  ),
  ProjectFilesUiStep(
    pattern: 'the user opens the files of {string} on this computer',
    handler: _openFiles,
  ),
  ProjectFilesUiStep(
    pattern: 'the client {string} opens the files of {string}',
    handler: _openFilesOnClient,
  ),
  ProjectFilesUiStep(
    pattern: 'the app lists the files of {string}',
    handler: _checkFolderListed,
  ),
  ProjectFilesUiStep(
    pattern: '{string} is offline',
    handler: _checkHolderIsOffline,
  ),
  ProjectFilesUiStep(
    pattern: 'the user opens the files of {string}',
    handler: _openFiles,
  ),
  ProjectFilesUiStep(
    pattern: 'the app says the files are on {string} and when it was seen',
    handler: _checkHolderIsNamed,
  ),
  ProjectFilesUiStep(
    pattern: 'the task {string} of the project {string} works on {string}',
    handler: _saveTaskOnBranch,
  ),
  ProjectFilesUiStep(
    pattern: 'the user taps {string} on the task {string}',
    handler: _pressOnTask,
  ),
  ProjectFilesUiStep(
    pattern: 'the app shows the files of {string} on the branch {string}',
    handler: _checkFilesOnBranch,
  ),
  ProjectFilesUiStep(
    pattern: 'the tasks {string} and {string} are in the project {string}',
    handler: _saveStartedAndWaitingTask,
  ),
  ProjectFilesUiStep(
    pattern: 'the user opens either task',
    handler: _rememberEitherTask,
  ),
  ProjectFilesUiStep(
    pattern: 'the task offers {string}',
    handler: _checkEitherTaskOffers,
  ),
];

Future<void> _saveHolder(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String runnerName, String projectName] = captures.texts;
  await world.projects.findOrAddProject(projectName);
  world.addOfflineHolder(runnerName, galleryNow.subtract(_timeSinceSeen));
}

Future<void> _saveFolderOfThisComputer(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String projectName, String folder] = captures.texts;
  await world.addFolderProject(
    projectName: projectName,
    folder: folder,
    computerId: world.projects.app.dependencies.deviceRepository
        .currentDevice()
        .id,
  );
  world.letComputerAnswer(folder);
}

Future<void> _saveFolderOfRunner(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String projectName, String folder, String runnerName] =
      captures.texts;
  await world.addFolderProject(
    projectName: projectName,
    folder: folder,
    computerId: identifyScenarioRunnerDevice(runnerName),
  );
  world.addOfflineHolder(runnerName, galleryNow.subtract(_timeSinceSeen));
}

Future<void> _checkNoTaskRan(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.taskTitles, isEmpty);
}

Future<void> _openFilesOnClient(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String _, String projectName] = captures.texts;
  await world.openFiles(projectName);
}

Future<void> _checkFolderListed(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String fileName = nameFileOf(captures.texts.single);
  expect(find.textContaining(fileName, findRichText: true), findsWidgets);
}

Future<void> _checkHolderIsOffline(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.offlineHolderNames, <String>[captures.texts.single]);
}

Future<void> _openFiles(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openFiles(captures.texts.single);
}

Future<void> _checkHolderIsNamed(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder explanation = find.textContaining(
    captures.texts.single,
    findRichText: true,
  );
  expect(explanation, findsOneWidget);
  final RichText shown = world.tester.widget(
    find.descendant(
      of: explanation,
      matching: find.byType(RichText),
      matchRoot: true,
    ),
  );
  expect(shown.text.toPlainText(), contains(_timeSinceSeenText));
}

Future<void> _saveTaskOnBranch(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String projectName, String branch] = captures.texts;
  final Task task = await world.addTask(title, projectName);
  world.addRunOnBranch(task, branch);
}

Future<void> _pressOnTask(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String action, String title] = captures.texts;
  await world.openTask(title);
  await tapVisible(world.tester, _findTaskAction(action));
  await pumpFrames(world.tester);
}

Future<void> _checkFilesOnBranch(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String projectName, String branch] = captures.texts;
  final ProjectFilesRoute route = world.shownRoute as ProjectFilesRoute;
  expect(route.projectId, await world.projects.findOrAddProject(projectName));
  expect(route.branch, branch);
}

Future<void> _saveStartedAndWaitingTask(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String startedTitle, String waitingTitle, String projectName] =
      captures.texts;
  final Task started = await world.addTask(startedTitle, projectName);
  world.addRunOnBranch(started, 'task-branch');
  await world.addTask(waitingTitle, projectName);
}

Future<void> _rememberEitherTask(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.taskTitles, hasLength(2));
}

Future<void> _checkEitherTaskOffers(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String title in world.taskTitles) {
    await world.openTask(title);
    expect(_findTaskAction(captures.texts.single), findsOneWidget);
  }
}

Finder _findTaskAction(String action) {
  return find.byTooltip(RegExp(action, caseSensitive: false));
}
