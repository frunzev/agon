import 'package:agent_orchestration/features/projects/browse_files/file_pickers.dart';
import 'package:agent_orchestration/features/projects/browse_files/path_breadcrumb.dart';
import 'package:agent_orchestration/features/projects/browse_files/project_files_screen.dart';
import 'package:agent_orchestration/features/projects/browse_files/repository_file_screen.dart';
import 'package:flutter/material.dart' show TextButton;
import 'package:flutter_test/flutter_test.dart';

import '../features/projects/browse_files/file_screen_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'pages_ui_steps.dart';
import 'project_files_list_ui_steps.dart';
import 'project_files_ui_steps.dart';
import 'project_files_ui_world.dart';

const List<ProjectFilesUiStep> projectFilesPressSteps = <ProjectFilesUiStep>[
  ProjectFilesUiStep(
    pattern: 'the project {string} holds the file {string}',
    handler: _saveFile,
  ),
  ProjectFilesUiStep(
    pattern: 'the branch {string} of {string} holds the file {string}',
    handler: _saveFileOnBranch,
  ),
  ProjectFilesUiStep(
    pattern: 'the repository {string} of {string} holds the file {string}',
    handler: _saveFileInRepository,
  ),
  ProjectFilesUiStep(
    pattern: 'a runner with the file {string} of {string} comes online',
    handler: _bringRunnerOnline,
  ),
  ProjectFilesUiStep(
    pattern: 'the runner takes long to answer',
    handler: _holdAnswers,
  ),
  ProjectFilesUiStep(
    pattern: 'the folder {string} of {string} is deleted',
    handler: _deleteFolder,
  ),
  ProjectFilesUiStep(
    pattern: 'the user presses {string} in the list of files',
    handler: _pressEntry,
  ),
  ProjectFilesUiStep(
    pattern: 'the user chooses the repository {string}',
    handler: _chooseRepository,
  ),
  ProjectFilesUiStep(
    pattern: 'the user chooses the branch {string}',
    handler: _chooseBranch,
  ),
  ProjectFilesUiStep(
    pattern: 'the list of files shows {string}',
    handler: _checkListed,
  ),
  ProjectFilesUiStep(
    pattern: 'the list of files no longer shows {string}',
    handler: _checkNotListed,
  ),
  ProjectFilesUiStep(
    pattern: 'pressing {string} again hides {string}',
    handler: _checkFolderCloses,
  ),
  ProjectFilesUiStep(
    pattern: 'the app shows the text of {string}',
    handler: _checkFileText,
  ),
  ProjectFilesUiStep(
    pattern: 'the path above the text leads back to the list of files',
    handler: _checkPathLeadsBack,
  ),
  ProjectFilesUiStep(
    pattern: 'the page {string} opens',
    handler: _checkOpenPage,
  ),
];

Finder findPathParts() {
  return find.descendant(
    of: find.byType(PathBreadcrumb),
    matching: find.byType(TextButton),
  );
}

Future<void> pressFileRow(WidgetTester tester, String entryName) {
  return pressOn(tester, findFileRow(entryName));
}

Future<void> expectLeadsBack(WidgetTester tester, Finder pathPart) async {
  expect(find.byType(RepositoryFileScreen), findsOneWidget);

  await pressOn(tester, pathPart);

  expect(find.byType(RepositoryFileScreen), findsNothing);
  expect(find.byType(ProjectFilesScreen), findsOneWidget);
}

Future<void> _saveFile(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final [String projectName, String path] = captures.texts;
  return world.addProjectWithFiles(projectName, <String>[path]);
}

Future<void> _saveFileOnBranch(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final [String branch, String projectName, String path] = captures.texts;
  return world.addProjectWithFiles(projectName, <String>[
    path,
  ], branch: branch);
}

Future<void> _saveFileInRepository(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final [String repositoryPath, String projectName, String filePath] =
      captures.texts;
  return world.addRepositoryWithFile(
    projectName,
    repositoryPath: repositoryPath,
    filePath: filePath,
  );
}

Future<void> _bringRunnerOnline(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final [String filePath, String projectName] = captures.texts;
  return world.bringRunnerOnline(projectName, filePath);
}

Future<void> _holdAnswers(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.holdAnswers();
}

Future<void> _deleteFolder(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  final [String folder, String projectName] = captures.texts;
  return world.deleteFolder(folder, projectName);
}

Future<void> _pressEntry(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => pressFileRow(world.tester, captures.texts.single);

Future<void> _chooseRepository(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => choosePickerOption(
  world.tester,
  label: repositoryPickerLabel,
  option: captures.texts.single,
);

Future<void> _chooseBranch(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => choosePickerOption(
  world.tester,
  label: branchPickerLabel,
  option: captures.texts.single,
);

Future<void> _checkListed(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findFileRow(captures.texts.single), findsOneWidget);
}

Future<void> _checkNotListed(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findFileRow(captures.texts.single), findsNothing);
}

Future<void> _checkFolderCloses(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String folder, String file] = captures.texts;
  await pressFileRow(world.tester, folder);

  expect(findFileRow(folder), findsOneWidget);
  expect(findFileRow(file), findsNothing);
}

Future<void> _checkFileText(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPage(captures.texts.single), findsOneWidget);
  expect(find.textContaining(shownFileText, findRichText: true), findsWidgets);
}

Future<void> _checkPathLeadsBack(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) => expectLeadsBack(world.tester, findPathParts().last);

Future<void> _checkOpenPage(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(findPage(captures.texts.single), findsOneWidget);
}
