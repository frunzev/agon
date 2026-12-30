import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/projects/api.dart';
import 'package:agent_orchestration/features/workspaces/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';

Widget buildProjectsScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return ProjectsScreen(
    projectRepository: dependencies.projectRepository,
    workspaceRepository: dependencies.workspaceRepository,
    taskRepository: dependencies.taskRepository,
    clock: dependencies.clock,
    navigation: navigation,
  );
}

Widget buildProjectScreen({
  required ProjectRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return ProjectScreen(
    projectId: route.projectId,
    projectRepository: dependencies.projectRepository,
    workspaceRepository: dependencies.workspaceRepository,
    taskRepository: dependencies.taskRepository,
    ruleRepository: dependencies.ruleRepository,
    deviceRepository: dependencies.deviceRepository,
    navigation: navigation,
  );
}

Widget buildWorkspaceSwitcherScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return WorkspaceSwitcherScreen(
    dependencies: dependencies,
    navigation: navigation,
  );
}

Widget buildProjectFilesScreen({
  required ProjectFilesRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return ProjectFilesScreen(
    route: route,
    projectRepository: dependencies.projectRepository,
    fileRepository: dependencies.fileRepository,
    clock: dependencies.clock,
    navigation: navigation,
  );
}

Widget buildProjectRequirementsScreen({
  required ProjectRequirementsRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return ProjectRequirementsScreen(
    route: route,
    projectRepository: dependencies.projectRepository,
    fileRepository: dependencies.fileRepository,
    requirementReviewRepository: dependencies.requirementReviewRepository,
    navigation: navigation,
  );
}

Widget buildProjectRulesScreen({
  required ProjectRulesRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return ProjectRulesScreen(
    projectId: route.projectId,
    ruleRepository: dependencies.ruleRepository,
    workspaceRepository: dependencies.workspaceRepository,
    projectRepository: dependencies.projectRepository,
    navigation: navigation,
  );
}

Widget buildRepositoryFileScreen({
  required RepositoryFileRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return RepositoryFileScreen(
    route: route,
    projectRepository: dependencies.projectRepository,
    fileRepository: dependencies.fileRepository,
    navigation: navigation,
  );
}
