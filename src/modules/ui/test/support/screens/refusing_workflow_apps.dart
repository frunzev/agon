import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../app_harness.dart';
import 'planned_refusal.dart';
import 'refusing_library_action_repositories.dart';

const SectionRoute _workflowsRoute = SectionRoute(AppSection.workflows);

typedef RefusingWorkflowApp = ({
  WorkflowRepository workflowRepository,
  AppNavigation navigation,
});

Future<RefusingWorkflowApp> openRouteWithRefusingWorkflows(
  WidgetTester tester, {
  required Size size,
  required PlannedRefusal refusal,
  required AppDependencies gallery,
  required AppRoute route,
}) async {
  final WorkflowRepository workflowRepository = RefusingWorkflowRepository(
    stored: gallery.workflowRepository,
    refusal: refusal,
  );
  final AppNavigation navigation = await pumpApp(
    tester,
    size: size,
    route: _workflowsRoute,
    dependencies: replaceRepositories(
      gallery,
      workflowRepository: workflowRepository,
    ),
  );
  navigation.openRoute(route);
  await pumpFrames(tester);
  return (workflowRepository: workflowRepository, navigation: navigation);
}
