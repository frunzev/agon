import 'package:agent_orchestration/features/projects/browse_files/image_preview.dart';
import 'package:agent_orchestration/features/projects/browse_files/unavailable_preview.dart';
import 'package:agent_orchestration/shared/content/code_view.dart';
import 'package:agent_orchestration/shared/content/markdown_view.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/projects/browse_files/files_screen_pumps.dart';
import '../support/app_harness.dart';
import '../support/fakes/fake_file_repository.dart';
import '../support/gallery/gallery_files.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'project_files_ui_world.dart';

const Map<String, Type> shownFileKinds = <String, Type>{
  'a picture': ImagePreview,
  'formatted text': MarkdownView,
  'code': CodeView,
  'a file without a preview': UnavailablePreview,
};

final List<StepDefinition<ProjectFilesUiWorld>> projectFileKindSteps =
    <StepDefinition<ProjectFilesUiWorld>>[
      ...listPressSteps<ProjectFilesUiWorld>(),
      const StepDefinition<ProjectFilesUiWorld>(
        pattern: 'the repository of {string} holds {string}',
        handler: _checkHeld,
      ),
      const StepDefinition<ProjectFilesUiWorld>(
        pattern: 'the user opens {string} of {string}',
        handler: _openFile,
      ),
      for (final MapEntry<String, Type> kind in shownFileKinds.entries)
        StepDefinition<ProjectFilesUiWorld>(
          pattern: 'the app shows it as ${kind.key}',
          handler: _checkShownBy(kind.value),
        ),
      const StepDefinition<ProjectFilesUiWorld>(
        pattern: '{string} is copied',
        handler: _checkCopied,
      ),
    ];

Future<void> _checkHeld(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String projectName, String path] = captures.texts;
  final List<String> addresses = <String>[
    for (final Repository repository in _findProject(
      world,
      projectName,
    ).repositories)
      repository.address,
  ];
  final Iterable<FakeRepositoryFile> heldFiles = galleryRepositoryFiles.where(
    (FakeRepositoryFile file) =>
        file.path == path && addresses.contains(file.repositoryAddress),
  );
  expect(heldFiles, hasLength(1));
}

Future<void> _openFile(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String path, String projectName] = captures.texts;
  await openProjectFile(world, projectName: projectName, path: path);
}

StepHandler<ProjectFilesUiWorld> _checkShownBy(Type viewer) {
  return (
    ProjectFilesUiWorld world,
    StepCaptures captures,
    DataTable table,
  ) async => expectOnlyViewer(viewer);
}

Future<void> _checkCopied(
  ProjectFilesUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.copiedTexts, captures.texts);
}

void expectOnlyViewer(Type viewer) {
  for (final Type shownKind in shownFileKinds.values) {
    expect(
      find.byType(shownKind),
      shownKind == viewer ? findsOneWidget : findsNothing,
      reason: '$shownKind',
    );
  }
}

Future<void> openProjectFile(
  ProjectFilesUiWorld world, {
  required String projectName,
  required String path,
}) async {
  final FilesFromRunner source =
      galleryFileSources[galleryAppRepositoryAddress]! as FilesFromRunner;
  world.copiedTexts = recordClipboardTexts(world.tester);
  await world.app.openApp(
    RepositoryFileRoute(
      filesRoute: ProjectFilesRoute(
        projectId: _findProject(world, projectName).id,
        repositoryAddress: galleryAppRepositoryAddress,
      ),
      source: source,
      branch: source.branches.first,
      path: path,
    ),
  );
  await pumpFrames(world.tester);
}

Project _findProject(ProjectFilesUiWorld world, String name) {
  return world.app.dependencies.projectRepository
      .listProjects(
        world.app.dependencies.workspaceRepository.currentWorkspace().id,
      )
      .singleWhere((Project project) => project.name == name);
}
