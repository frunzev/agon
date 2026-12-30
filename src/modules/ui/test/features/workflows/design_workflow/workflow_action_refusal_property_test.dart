import 'package:agent_orchestration/features/workflows/design_workflow/workflow_quick_start.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/list_harness.dart';
import '../../../support/screens/planned_refusal.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../../../support/screens/refusing_work_repositories.dart';
import '../../../support/screens/refusing_workflow_apps.dart';
import 'workflow_detail_scene.dart';

const WorkflowId _changedWorkflowId = GalleryWorkflowIds.trainRanker;
const SectionRoute _workflowsRoute = SectionRoute(AppSection.workflows);

final class _WorkflowPage {
  late WorkflowRepository workflowRepository;
  late AppNavigation navigation;

  Future<void> openChange(
    WidgetTester tester, {
    required Size size,
    required PlannedRefusal refusal,
  }) async {
    final RefusingWorkflowApp app = await openRouteWithRefusingWorkflows(
      tester,
      size: size,
      refusal: refusal,
      gallery: buildGalleryDependencies(),
      route: const WorkflowChangeRoute(_changedWorkflowId),
    );
    workflowRepository = app.workflowRepository;
    navigation = app.navigation;
  }

  Future<void> openDetail(
    WidgetTester tester, {
    required Size size,
    required PlannedRefusal refusal,
  }) async {
    final AppDependencies gallery = buildDependenciesWithProjects(
      oneDetailProject,
    );
    navigation = await pumpApp(
      tester,
      size: size,
      route: _workflowsRoute,
      dependencies: replaceRepositories(
        gallery,
        taskRepository: RefusingTaskRepository(
          stored: gallery.taskRepository,
          refusal: refusal,
        ),
      ),
    );
    navigation.openRoute(
      const WorkflowDetailRoute(GalleryWorkflowIds.release),
    );
    await pumpFrames(tester);
  }

  void expectChangeSettled() {
    expect(workflowRepository.findPendingChange(_changedWorkflowId), isNull);
    expect(navigation.routes, const <AppRoute>[_workflowsRoute]);
  }
}

RefusedActionCase _buildChangeCase({
  required String functionName,
  required String actionLabel,
}) {
  final _WorkflowPage page = _WorkflowPage();

  return RefusedActionCase(
    functionName: functionName,
    actionLabel: actionLabel,
    openPage: page.openChange,
    performAction: (tester) => tapButtonLabelled(tester, actionLabel),
    expectSucceeded: (tester) => page.expectChangeSettled(),
  );
}

RefusedActionCase _buildStartNowCase() {
  final _WorkflowPage page = _WorkflowPage();

  return RefusedActionCase(
    functionName: 'start_now',
    actionLabel: startNowLabel,
    openPage: page.openDetail,
    performAction: (tester) => tapButtonLabelled(tester, startNowLabel),
    expectSucceeded: (tester) {
      expect(page.navigation.routes.last, isA<TaskRunRoute>());
    },
  );
}

void main() {
  registerRefusedActionProperties(
    _buildChangeCase(
      functionName: 'discard_change',
      actionLabel: 'Discard change',
    ),
    seed: 91801,
  );
  registerRefusedActionProperties(
    _buildChangeCase(functionName: 'sign_change', actionLabel: 'Sign change'),
    seed: 91811,
  );
  registerRefusedActionProperties(_buildStartNowCase(), seed: 91821);
}
