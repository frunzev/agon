import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/projects/browse_files/file_content_view.dart';
import 'package:agent_orchestration/features/projects/browse_files/files_page_parts.dart';
import 'package:agent_orchestration/features/projects/browse_files/no_runner_text.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_file_panel.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/repository/file_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/fresh_app_pumps.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_app_server_refusals.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/escaped_problems.dart';
import 'support/scripted_task_files.dart';

const String _path = 'lib/notes.txt';
const String _missingRepositoryText =
    'The project no longer has the repository of this file';
const String _missingBranchText = 'This run has no branch yet';

typedef _RepositoryCase = ({Project project, String address, String folder});
typedef _ProblemCase = ({
  String taskPath,
  Project? project,
  String? branch,
  FileRepository files,
  String problem,
});

_RepositoryCase _randomRepository(Random random) {
  final Project project = pickOne(random, <Project>[
    for (final Project project in galleryProjects)
      if (project.repositories.isNotEmpty) project,
  ]);
  final String address = pickOne(random, project.repositories).address;
  return (project: project, address: address, folder: address.split('/').last);
}

FakeFileRepository _storeFile(String address, String text) {
  return FakeFileRepository(
    sources: <String, RepositoryFileSource>{address: taskFilesOfRunner},
    files: <FakeRepositoryFile>[
      FakeRepositoryFile(
        repositoryAddress: address,
        path: _path,
        size: text.length,
        preview: TextFilePreview(text),
      ),
    ],
  );
}

List<_ProblemCase> _listProblemCases(Random random) {
  final _RepositoryCase repository = _randomRepository(random);
  final String taskPath = '${repository.folder}/$_path';
  final String missingPath = 'missing-${random.nextInt(100)}.txt';
  final FakeFileRepository files = _storeFile(repository.address, 'text');
  return <_ProblemCase>[
    (
      taskPath: taskPath,
      project: null,
      branch: shownTaskBranch,
      files: files,
      problem: _missingRepositoryText,
    ),
    (
      taskPath: 'unknown/$_path',
      project: repository.project,
      branch: shownTaskBranch,
      files: files,
      problem: _missingRepositoryText,
    ),
    (
      taskPath: taskPath,
      project: repository.project,
      branch: null,
      files: files,
      problem: _missingBranchText,
    ),
    (
      taskPath: taskPath,
      project: repository.project,
      branch: shownTaskBranch,
      files: FakeFileRepository(
        sources: const <String, RepositoryFileSource>{},
        files: const <FakeRepositoryFile>[],
      ),
      problem: describeNoRunnerTitle(
        describeRepositoryPath(repository.address),
      ),
    ),
    (
      taskPath: '${repository.folder}/$missingPath',
      project: repository.project,
      branch: shownTaskBranch,
      files: files,
      problem: describeRefusalAsShown('the file $missingPath does not exist'),
    ),
  ];
}

Future<void> _pumpPanel(
  WidgetTester tester,
  Random random, {
  required String taskPath,
  required Project? project,
  required String? branch,
  required FileRepository files,
  required VoidCallback onClosed,
}) {
  return pumpInFreshAppAtRandomWidth(
    tester,
    random: random,
    child: TaskFilePanel(
      taskPath: taskPath,
      shownPath: 'shown $taskPath',
      project: project,
      branch: branch,
      runnerId: GalleryDeviceIds.officeServer,
      fileRepository: files,
      onClosed: onClosed,
    ),
  );
}

Future<void> _pumpScriptedPanel(
  WidgetTester tester,
  Random random,
  Future<RepositoryFile> Function() readAnswer,
) {
  final _RepositoryCase repository = _randomRepository(random);
  return _pumpPanel(
    tester,
    random,
    taskPath: '${repository.folder}/$_path',
    project: repository.project,
    branch: shownTaskBranch,
    files: ScriptedTaskFiles(readAnswer),
    onClosed: () {},
  );
}

void main() {
  testWidgets('test_task_file_panel_property_shows_the_file_and_closes', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88471);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RepositoryCase repository = _randomRepository(random);
      final String taskPath = '${repository.folder}/$_path';
      final String text = 'text ${randomText(random)}';
      int closeCount = 0;
      await _pumpPanel(
        tester,
        random,
        taskPath: taskPath,
        project: repository.project,
        branch: shownTaskBranch,
        files: _storeFile(repository.address, text),
        onClosed: () => closeCount += 1,
      );
      await pumpFrames(tester);

      final FileContentView content = tester.widget<FileContentView>(
        find.byType(FileContentView),
      );
      expect(content.file.path, _path);
      expect((content.file.preview as TextFilePreview).text, text);
      expect(
        content.repositoryPath,
        describeRepositoryPath(repository.address),
      );
      final Text title = tester.widget<Text>(find.text('shown $taskPath'));
      expect(title.style!.fontWeight, AppFontWeights.bold);
      expect(find.byType(FilesProblem), findsNothing);
      await tester.tap(find.byTooltip(closeFileLabel));
      expect(closeCount, 1);
    }
  });

  testWidgets('test_task_file_panel_property_says_why_a_file_is_missing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88472);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      for (final _ProblemCase problemCase in _listProblemCases(random)) {
        await _pumpPanel(
          tester,
          random,
          taskPath: problemCase.taskPath,
          project: problemCase.project,
          branch: problemCase.branch,
          files: problemCase.files,
          onClosed: () {},
        );
        await pumpFrames(tester);

        final FilesProblem shown = tester.widget<FilesProblem>(
          find.byType(FilesProblem),
        );
        expect(shown.text, problemCase.problem);
        expect(find.byType(FileContentView), findsNothing);
      }
    }
  });

  testWidgets('test_task_file_panel_property_a_late_answer_is_harmless', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88473);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Completer<RepositoryFile> reading = Completer<RepositoryFile>();
      await _pumpScriptedPanel(tester, random, () => reading.future);
      await pumpFrames(tester);
      expect(find.byType(FilesProblem), findsNothing);
      expect(find.byType(FileContentView), findsNothing);

      await tester.pumpWidget(const SizedBox.shrink());
      if (random.nextBool()) {
        final String reason = 'Lost ${randomText(random)}';
        reading.completeError(PeopleFacingRefusal(reason));
      } else {
        reading.complete(
          const RepositoryFile(
            path: _path,
            size: 0,
            preview: TextFilePreview(''),
          ),
        );
      }
      await tester.pump();

      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_task_file_panel_property_a_defect_is_not_hidden', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88474);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FormatException defect = FormatException(randomText(random));

      final List<Object> escapedProblems = await collectEscapedProblems(
        () async {
          await _pumpScriptedPanel(tester, random, () async => throw defect);
          await pumpFrames(tester);
        },
      );

      expect(escapedProblems, <Object>[defect]);
      expect(find.byType(FilesProblem), findsNothing);
    }
  });
}
