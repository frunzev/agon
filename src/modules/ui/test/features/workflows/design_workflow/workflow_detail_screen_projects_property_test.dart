import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/workflow_quick_start.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/message_box_menus.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_scope_catalogs.dart';
import '../../projects/add_project/projects_page_inputs.dart';
import 'random_workflow_records.dart';
import 'workflow_detail_scene.dart';

const String _startInHeading = 'Start in';
const int _mostFurtherProjects = 7;

int _randomSeveral(Random random) => 2 + random.nextInt(_mostFurtherProjects);

List<Project> _randomProjects(Random random, {required int perWorkspace}) {
  return <Project>[
    for (int i = 0; i < perWorkspace; i += 1)
      for (final Workspace workspace in galleryWorkspaces)
        buildNamedProject(
          projectId: ProjectId('${workspace.name}-project-$i'),
          workspaceId: workspace.id,
          name: '${workspace.name} ${randomUniqueHostileName(random, i)}',
        ),
  ];
}

Future<DetailPage> _openStartablePage(
  WidgetTester tester,
  Random random, {
  required int projectsPerWorkspace,
}) {
  return openDetailPage(
    tester,
    random: random,
    workflow: randomSignableWorkflow(random),
    change: null,
    projects: _randomProjects(random, perWorkspace: projectsPerWorkspace),
    taskHold: null,
    taskRefusal: null,
  );
}

Future<DetailPage> _openAskingPage(WidgetTester tester, Random random) async {
  final DetailPage page = await _openStartablePage(
    tester,
    random,
    projectsPerWorkspace: _randomSeveral(random),
  );
  await tapDetailButton(tester, startNowLabel);
  return page;
}

List<Project> _listOpenProjects(DetailPage page) {
  final Workspace workspace = page.dependencies.workspaceRepository
      .currentWorkspace();
  return page.dependencies.projectRepository.listProjects(workspace.id);
}

void _expectMenuOffersOpenProjects(WidgetTester tester, DetailPage page) {
  expect(tester.takeException(), isNull);
  expect(find.text(_startInHeading), findsOneWidget);
  expect(listMenuOptions(tester), listProjectNames(_listOpenProjects(page)));
  _expectNothingStarted(page);
}

void _expectNothingStarted(DetailPage page) {
  expect(page.tasks.listTasks(), isEmpty);
  expect(page.navigation.routes, isNot(contains(isA<TaskRunRoute>())));
}

void _expectOnlyRunIn(DetailPage page, Project project) {
  final Task task = page.tasks.listTasks().single;
  final Run run = page.tasks.listRuns(task.id).single;
  expect(task.projectId, project.id);
  expect(task.doer, WorkflowDoer(page.workflow.id));
  expect(task.title, 'Run ${page.workflow.name}');
  expect(page.navigation.currentRoute, TaskRunRoute(run.id));
}

void main() {
  testWidgets('test_choose_start_project_property_several_projects_are_all_'
      'offered', (WidgetTester tester) async {
    final Random random = seededRandom(1220801);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await _openAskingPage(tester, random);

      _expectMenuOffersOpenProjects(tester, page);
    }
  });

  testWidgets('test_choose_start_project_property_the_run_is_in_the_picked_'
      'project', (WidgetTester tester) async {
    final Random random = seededRandom(1220802);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await _openAskingPage(tester, random);
      final Project picked = pickOne(random, _listOpenProjects(page));

      await chooseMenuOption(tester, picked.name);

      _expectOnlyRunIn(page, picked);
    }
  });

  testWidgets('test_choose_start_project_property_the_only_project_is_not_'
      'asked_for', (WidgetTester tester) async {
    final Random random = seededRandom(1220803);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await _openStartablePage(
        tester,
        random,
        projectsPerWorkspace: 1,
      );

      await tapDetailButton(tester, startNowLabel);

      expect(find.text(_startInHeading), findsNothing);
      _expectOnlyRunIn(page, _listOpenProjects(page).single);
    }
  });

  testWidgets('test_start_now_property_a_closed_menu_starts_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1220804);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await _openAskingPage(tester, random);

      await tester.tapAt(Offset.zero);
      await pumpFrames(tester);

      expect(listMenuOptions(tester), isEmpty);
      _expectNothingStarted(page);
      await tapDetailButton(tester, startNowLabel);
      _expectMenuOffersOpenProjects(tester, page);
    }
  });

  testWidgets('test_start_now_property_two_presses_open_one_menu', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1220805);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await _openStartablePage(
        tester,
        random,
        projectsPerWorkspace: _randomSeveral(random),
      );
      final Finder startNow = find.widgetWithText(AppButton, startNowLabel);

      await tester.ensureVisible(startNow);
      await tester.tap(startNow);
      await tester.tap(startNow);
      await pumpFrames(tester);

      _expectMenuOffersOpenProjects(tester, page);
    }
  });

  testWidgets('test_start_now_property_a_project_added_meanwhile_is_offered', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1220806);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await _openStartablePage(
        tester,
        random,
        projectsPerWorkspace: 1,
      );

      await page.dependencies.projectRepository.createProject(
        ProjectDraft(
          workspaceId: _listOpenProjects(page).single.workspaceId,
          name: 'added-${random.nextInt(1000)}',
          repositories: const <Repository>[],
          approvalPolicy: null,
        ),
      );
      await pumpFrames(tester);
      await tapDetailButton(tester, startNowLabel);

      expect(listMenuOptions(tester), hasLength(2));
      _expectMenuOffersOpenProjects(tester, page);
    }
  });

  testWidgets('test_start_now_property_a_workflow_deleted_meanwhile_starts_'
      'nothing', (WidgetTester tester) async {
    final Random random = seededRandom(1220807);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await _openAskingPage(tester, random);
      final Project picked = pickOne(random, _listOpenProjects(page));

      await page.workflows.deleteWorkflow(page.workflow.id);
      await pumpFrames(tester);
      await chooseMenuOption(tester, picked.name);

      expect(tester.takeException(), isNull);
      _expectNothingStarted(page);
    }
  });
}
