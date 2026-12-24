import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/screens/workflows.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

Widget buildWorkflowsScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return WorkflowsScreen(
    workflowRepository: dependencies.workflowRepository,
    workspaceRepository: dependencies.workspaceRepository,
    taskRepository: dependencies.taskRepository,
    jobRepository: dependencies.jobRepository,
    clock: dependencies.clock,
    navigation: navigation,
  );
}

Widget buildWorkflowDetailScreen({
  required WorkflowDetailRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return WorkflowDetailScreen(
    workflowId: route.workflowId,
    dependencies: dependencies,
    navigation: navigation,
  );
}

Widget buildWorkflowChangeScreen({
  required WorkflowChangeRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return WorkflowChangeScreen(
    workflowId: route.workflowId,
    workflowRepository: dependencies.workflowRepository,
    deviceRepository: dependencies.deviceRepository,
    clock: dependencies.clock,
    navigation: navigation,
  );
}
