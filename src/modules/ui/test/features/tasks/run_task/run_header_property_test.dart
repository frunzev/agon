import 'dart:math';

import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_header.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_side_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_terminal_panel.dart';
import 'package:agent_orchestration/features/tasks/shared/open_files_button.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/rules/support/random_file_patches.dart';
import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_copies.dart';
import '../../../support/widget_harness.dart';
import 'support/task_run_screen_scenes.dart';

const Key _ownActionKey = Key('own window action');

typedef _HeaderScene = ({
  AppDependencies dependencies,
  ListedTask listed,
  Run run,
  RunStep shownStep,
});

final class _NoProjects implements ProjectRepository {
  @override
  Project findProject(ProjectId projectId) {
    throw RecordNotFound(kind: 'project', identifier: projectId.value);
  }

  @override
  Object? noSuchMethod(Invocation invocation) {
    throw StateError('only one project was looked for');
  }
}

_HeaderScene _randomScene(Random random) {
  final Run plainRun = randomRunPageScene(random).run;
  final List<FileDiff> diffs = <FileDiff>[
    if (random.nextBool()) randomFileDiff(random, path: 'app/lib/main.dart'),
  ];
  final Run run = copyRunWithLog(
    plainRun,
    buildRunWithDiffs(random, diffs).log,
  );
  final RunPageScene scene = buildRunPageScene(
    run: run,
    openSteps: const <OpenPersonStep>[],
    approvals: const <ApprovalRequest>[],
  );
  final AppDependencies dependencies = random.nextInt(4) == 0
      ? replaceRepositories(
          scene.dependencies,
          projectRepository: _NoProjects(),
        )
      : scene.dependencies;
  return (
    dependencies: dependencies,
    listed: describeListedTask(
      task: scene.task,
      latestRun: run,
      approvals: const <ApprovalRequest>[],
      openSteps: const <OpenPersonStep>[],
    ),
    run: run,
    shownStep: pickOne(random, run.steps),
  );
}

RunHeader _buildHeader(
  _HeaderScene scene, {
  required AppNavigation navigation,
  required List<Widget>? windowActions,
  required List<RunPanelContent> openedPanels,
}) {
  return RunHeader(
    run: scene.run,
    listed: scene.listed,
    workflow: findWorkflowForDoer(
      scene.listed.task.doer,
      scene.dependencies.workflowRepository.listWorkflows(),
    ),
    shownStep: scene.shownStep,
    dependencies: scene.dependencies,
    navigation: navigation,
    runWindowOpener: null,
    windowActions: windowActions,
    onPanelOpened: openedPanels.add,
  );
}

bool _hasChangedFiles(Run run) {
  return run.log.any((LogLine line) {
    final ToolActivity? activity = line.toolActivity;
    return activity is ToolOutput && activity.fileDiffs.isNotEmpty;
  });
}

Future<void> _press(WidgetTester tester, String label) async {
  final Finder button = find.byTooltip(label);
  await tester.ensureVisible(button);
  await tester.tap(button);
  await pumpFrames(tester);
}

Future<void> _expectChangesOpen(
  WidgetTester tester,
  _HeaderScene scene,
  List<RunPanelContent> openedPanels,
) async {
  if (!_hasChangedFiles(scene.run)) {
    expect(find.byTooltip(changedFilesLabel), findsNothing);
    return;
  }
  openedPanels.clear();
  await _press(tester, changedFilesLabel);
  expect(openedPanels, <Matcher>[isA<ChangedFilesContent>()]);
}

Future<void> _expectTerminalOpens(
  WidgetTester tester,
  _HeaderScene scene,
  List<RunPanelContent> openedPanels,
) async {
  final TerminalPlace? place = findStepTerminalPlace(
    run: scene.run,
    step: scene.shownStep,
    dependencies: scene.dependencies,
  );
  if (place == null) {
    expect(find.byTooltip(taskTerminalLabel), findsNothing);
    return;
  }
  openedPanels.clear();
  await _press(tester, taskTerminalLabel);
  final TerminalContent content = openedPanels.single as TerminalContent;
  expect(content.place, place);
  expect(content.place.runId, scene.run.id);
  expect(content.place.runnerId, scene.shownStep.runner);
}

Future<void> _expectFilesOpen(
  WidgetTester tester,
  _HeaderScene scene,
  AppNavigation navigation,
) async {
  if (scene.dependencies.projectRepository is _NoProjects) {
    expect(find.byTooltip(openFilesLabel), findsNothing);
    return;
  }
  await _press(tester, openFilesLabel);
  final AppRoute opened = navigation.currentRoute;
  expect(opened, isA<ProjectFilesRoute>());
  expect((opened as ProjectFilesRoute).projectId, scene.listed.task.projectId);
  expect(opened.branch, scene.run.worktreeBranch);
}

void main() {
  testWidgets('test_run_header_property_opens_what_the_run_has', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88451);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final _HeaderScene scene = _randomScene(random);
      final AppNavigation navigation = AppNavigation(
        initialRoute: TaskRunRoute(scene.run.id),
      );
      final List<RunPanelContent> openedPanels = <RunPanelContent>[];
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: _buildHeader(
          scene,
          navigation: navigation,
          windowActions: null,
          openedPanels: openedPanels,
        ),
      );

      expect(tester.takeException(), isNull);
      expect(find.byType(RunPageHeader), findsOneWidget);
      await _expectChangesOpen(tester, scene, openedPanels);
      await _expectTerminalOpens(tester, scene, openedPanels);
      await _expectFilesOpen(tester, scene, navigation);
    }
  });

  testWidgets('test_run_header_property_a_run_window_adds_its_own_actions', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88452);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final _HeaderScene scene = _randomScene(random);
      final AppNavigation navigation = AppNavigation.limitedToRunPages(
        runId: scene.run.id,
      );
      final List<RunPanelContent> openedPanels = <RunPanelContent>[];
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(
          random,
          least: runWindowSize.width,
          most: widestWidth,
        ),
        child: _buildHeader(
          scene,
          navigation: navigation,
          windowActions: const <Widget>[SizedBox(key: _ownActionKey)],
          openedPanels: openedPanels,
        ),
      );

      expect(tester.takeException(), isNull);
      expect(find.byType(RunWindowHeader), findsOneWidget);
      expect(find.byKey(_ownActionKey), findsOneWidget);
      expect(find.byTooltip(taskTerminalLabel), findsNothing);
      await _expectChangesOpen(tester, scene, openedPanels);
      await _expectFilesOpen(tester, scene, navigation);
    }
  });
}
