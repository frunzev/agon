import 'package:agent_orchestration/features/workflows/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';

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
