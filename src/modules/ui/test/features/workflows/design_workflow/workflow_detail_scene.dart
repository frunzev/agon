import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/workflow_detail_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/fakes/support/task_inputs.dart';
import '../../../support/app_harness.dart';
import '../../../support/fake_task_work_links.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/screens/held_save_repositories.dart';
import '../../../support/screens/planned_refusal.dart';
import '../../../support/screens/random_width_routes.dart';
import '../../../support/screens/refusing_work_repositories.dart';
import 'random_workflow_records.dart';

const SectionRoute detailWorkflowsRoute = SectionRoute(AppSection.workflows);

final DateTime detailNow = galleryNow;
final List<Project> oneDetailProject = <Project>[galleryProjects.first];

typedef DetailPage = ({
  Workflow workflow,
  WorkflowChange? change,
  FakeWorkflowRepository workflows,
  FakeTaskRepository tasks,
  AppDependencies dependencies,
  AppNavigation navigation,
});

WorkflowDetailScreen buildDetailScreen({
  required WorkflowId workflowId,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return WorkflowDetailScreen(
    workflowId: workflowId,
    dependencies: dependencies,
    navigation: navigation,
  );
}

Future<DetailPage> openDetailPage(
  WidgetTester tester, {
  required Random random,
  required Workflow workflow,
  required WorkflowChange? change,
  required List<Project> projects,
  required SaveHold? taskHold,
  required PlannedRefusal? taskRefusal,
}) async {
  final FakeWorkflowRepository workflows = buildRecordRepository(
    workflows: <Workflow>[workflow],
    changes: <WorkflowChange>[?change],
  );
  final FakeTaskRepository tasks = buildTaskRepository(
    tasks: const <Task>[],
    runs: const <Run>[],
    workflows: workflows,
  );
  workflows.linkWork(
    taskWork: buildTaskWorkOver(tasks),
    approvalRepository: FakeApprovalRepository(
      approvals: const <ApprovalRequest>[],
    ),
  );
  TaskRepository shownTasks = tasks;
  if (taskHold != null) {
    shownTasks = HeldTaskRepository(stored: tasks, saveHold: taskHold);
  }
  if (taskRefusal != null) {
    shownTasks = RefusingTaskRepository(stored: tasks, refusal: taskRefusal);
  }
  final AppDependencies gallery = buildGalleryDependencies();
  final AppDependencies dependencies = replaceRepositories(
    gallery,
    projectRepository: buildProjectRepositoryOver(gallery, projects),
    workflowRepository: workflows,
    taskRepository: shownTasks,
  );
  final AppNavigation navigation = await openRouteAtRandomWidth(
    tester,
    random: random,
    sectionRoute: detailWorkflowsRoute,
    openedRoute: WorkflowDetailRoute(workflow.id),
    dependencies: dependencies,
  );
  return (
    workflow: workflow,
    change: change,
    workflows: workflows,
    tasks: tasks,
    dependencies: dependencies,
    navigation: navigation,
  );
}

Future<DetailPage> openRandomDetailPage(WidgetTester tester, Random random) {
  final Workflow workflow = randomStoredWorkflow(random, index: 0);
  final bool hasChange = workflow.signature != null && random.nextBool();
  return openDetailPage(
    tester,
    random: random,
    workflow: workflow,
    change: hasChange ? randomChangeOf(random, workflow) : null,
    projects: oneDetailProject,
    taskHold: null,
    taskRefusal: null,
  );
}

Future<void> tapDetailButton(WidgetTester tester, String label) async {
  final Finder button = find.widgetWithText(AppButton, label);
  await tester.ensureVisible(button);
  await tester.tap(button, warnIfMissed: false);
  await pumpFrames(tester);
}
