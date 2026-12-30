import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/workflow_detail_screen.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_quick_start.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_text.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/list_harness.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/back_link_steps.dart';
import '../../../support/screens/random_width_routes.dart';
import 'random_workflow_records.dart';
import 'workflow_detail_scene.dart';

Workflow _removeSignature(Workflow workflow) {
  return Workflow(
    id: workflow.id,
    name: workflow.name,
    availability: workflow.availability,
    agents: workflow.agents,
    connections: workflow.connections,
    signature: null,
  );
}

Future<DetailPage> _openWorkflow(
  WidgetTester tester,
  Random random, {
  required Workflow workflow,
  required WorkflowChange? change,
}) {
  return openDetailPage(
    tester,
    random: random,
    workflow: workflow,
    change: change,
    projects: oneDetailProject,
    taskHold: null,
    taskRefusal: null,
  );
}

void main() {
  testWidgets('test_workflow_detail_screen_property_back_link_returns_to_'
      'workflows', (WidgetTester tester) async {
    final Random random = seededRandom(1220601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final DetailPage page = await openRandomDetailPage(tester, random);

      await tapBackLink(tester);

      expect(page.navigation.routes, const <AppRoute>[detailWorkflowsRoute]);
    }
  });

  testWidgets('test_workflow_detail_screen_sign_property_signs_with_this_'
      'device', (WidgetTester tester) async {
    final Random random = seededRandom(1220602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Workflow workflow = _removeSignature(
        randomSignableWorkflow(random),
      );
      final DetailPage page = await _openWorkflow(
        tester,
        random,
        workflow: workflow,
        change: null,
      );

      await tapDetailButton(tester, signWorkflowLabel);

      final Workflow signed = page.workflows.findWorkflow(workflow.id);
      expect(signed.signature?.signedBy, GalleryDeviceIds.airLaptop);
      expect(find.text(signWorkflowLabel), findsNothing);
      expect(find.text(startNowLabel), findsOneWidget);
    }
  });

  testWidgets('test_workflow_detail_screen_property_a_changed_workflow_opens_'
      'its_change', (WidgetTester tester) async {
    final Random random = seededRandom(1220603);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Workflow workflow = randomSignableWorkflow(random);
      final DetailPage page = await _openWorkflow(
        tester,
        random,
        workflow: workflow,
        change: randomChangeOf(random, workflow),
      );

      await tapDetailButton(tester, reviewChangeLabel);

      expect(page.navigation.routes, <AppRoute>[
        detailWorkflowsRoute,
        WorkflowDetailRoute(workflow.id),
        WorkflowChangeRoute(workflow.id),
      ]);
    }
  });

  testWidgets('test_workflow_detail_screen_start_now_property_without_a_'
      'project_it_asks_agon', (WidgetTester tester) async {
    final Random random = seededRandom(1220604);
    final AppDependencies dependencies = buildDependenciesWithProjects(
      const <Project>[],
    );
    final List<Workflow> signedWorkflows = <Workflow>[
      for (final Workflow workflow
          in dependencies.workflowRepository.listWorkflows())
        if (findSignatureState(
              workflow,
              dependencies.workflowRepository.findPendingChange(workflow.id),
            ) ==
            SignatureState.signed)
          workflow,
    ];

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Workflow workflow = pickOne(random, signedWorkflows);
      final AppRoute detailRoute = WorkflowDetailRoute(workflow.id);
      final AppNavigation navigation = await openRouteAtRandomWidth(
        tester,
        random: random,
        sectionRoute: detailWorkflowsRoute,
        openedRoute: detailRoute,
        dependencies: dependencies,
      );
      final int taskCount = dependencies.taskRepository.listTasks().length;

      await tapDetailButton(tester, startNowLabel);

      expect(navigation.isAgonOpen, isTrue);
      expect(navigation.currentRoute, detailRoute);
      expect(dependencies.taskRepository.listTasks().length, taskCount);
    }
  });
}
