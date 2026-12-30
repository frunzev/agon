import 'package:agent_orchestration/features/projects/browse_files/file_pickers.dart';
import 'package:agent_orchestration/features/projects/browse_files/file_tree_view.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_place_steps.dart';
import 'project_files_ui_steps.dart';
import 'project_files_ui_world.dart';

const String _shownProject = 'api';
const String _shownFile = 'README.md';

Finder findFileRow(String entryName) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is FileTreeRow && widget.name == entryName,
  );
}

Finder _findRowIcon(String entryName, AppIconKind kind) {
  return find.descendant(
    of: findFileRow(entryName),
    matching: find.byWidgetPredicate(
      (Widget widget) => widget is AppIcon && widget.kind == kind,
    ),
  );
}

Future<void> _saveFolderAndFile(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String projectName, String folder, String file] = captures.texts;
  await world.addProjectWithFiles(projectName, <String>[
    '$folder/main.rs',
    file,
  ]);
}

Future<void> _checkEntryIcons(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String folder, String file] = captures.texts;
  expect(_findRowIcon(folder, AppIconKind.project), findsOneWidget);
  expect(_findRowIcon(folder, AppIconKind.file), findsNothing);
  expect(_findRowIcon(file, AppIconKind.file), findsOneWidget);
  expect(_findRowIcon(file, AppIconKind.project), findsNothing);
}

Future<void> _placeAgonOnTheRight(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await choosePlacement(AgonPlacement.panel)(
    world.projects.app,
    captures,
    table,
  );
  await world.addProjectWithFiles(_shownProject, const <String>[_shownFile]);
}

Future<void> _checkChoicesShareOneLine(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.projects.app.openAgon();
  await checkPanel(world.projects.app, captures, table);

  final Rect repository = world.tester.getRect(find.byType(RepositoryPicker));
  final Rect branch = world.tester.getRect(find.byType(BranchPicker));
  final Rect firstRow = world.tester.getRect(find.byType(FileTreeRow).first);
  expect(repository.center.dy, branch.center.dy);
  expect(repository.bottom, lessThanOrEqualTo(firstRow.top));
  expect(branch.bottom, lessThanOrEqualTo(firstRow.top));
}

const List<ProjectFilesUiStep> projectFilesListSteps = <ProjectFilesUiStep>[
  ProjectFilesUiStep(
    pattern:
        'the project {string} holds the folder {string} and the file {string}',
    handler: _saveFolderAndFile,
  ),
  ProjectFilesUiStep(
    pattern: '{string} shows a folder icon and {string} shows a file icon',
    handler: _checkEntryIcons,
  ),
  ProjectFilesUiStep(
    pattern: 'Agon is to the right of the page',
    handler: _placeAgonOnTheRight,
  ),
  ProjectFilesUiStep(
    pattern:
        'the repository and branch choices are on one line above the list',
    handler: _checkChoicesShareOneLine,
  ),
];
