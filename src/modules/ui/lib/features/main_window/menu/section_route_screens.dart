import 'package:agent_orchestration/features/main_window/menu/device_route_screens.dart';
import 'package:agent_orchestration/features/main_window/menu/library_route_screens.dart';
import 'package:agent_orchestration/features/main_window/menu/more_screen.dart';
import 'package:agent_orchestration/features/main_window/menu/project_route_screens.dart';
import 'package:agent_orchestration/features/main_window/menu/workflow_route_screens.dart';
import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';

Widget buildSectionScreen({
  required AppSection section,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  switch (section) {
    case AppSection.approvals:
      return ApprovalsScreen(
        approvalRepository: dependencies.approvalRepository,
        personStepRepository: dependencies.personStepRepository,
        unconfirmedWorkRepository: dependencies.unconfirmedWorkRepository,
        taskRepository: dependencies.taskRepository,
        workflowRepository: dependencies.workflowRepository,
        deviceRepository: dependencies.deviceRepository,
        clock: dependencies.clock,
        navigation: navigation,
      );
    case AppSection.tasks:
      return TasksScreen(dependencies: dependencies, navigation: navigation);
    case AppSection.jobs:
      return JobsScreen(
        jobRepository: dependencies.jobRepository,
        workflowRepository: dependencies.workflowRepository,
        projectRepository: dependencies.projectRepository,
        deviceRepository: dependencies.deviceRepository,
        clock: dependencies.clock,
        navigation: navigation,
      );
    case AppSection.more:
      return MoreScreen(
        workspaceRepository: dependencies.workspaceRepository,
        navigation: navigation,
      );
    case AppSection.skills:
      return buildSkillsScreen(
        dependencies: dependencies,
        navigation: navigation,
      );
    case AppSection.rules:
      return buildRulesScreen(
        dependencies: dependencies,
        navigation: navigation,
      );
    case AppSection.settings:
      return buildSettingsScreen(dependencies);
    case AppSection.devices:
      return buildDevicesScreen(
        dependencies: dependencies,
        navigation: navigation,
      );
    case AppSection.projects:
      return buildProjectsScreen(
        dependencies: dependencies,
        navigation: navigation,
      );
    case AppSection.workflows:
      return buildWorkflowsScreen(
        dependencies: dependencies,
        navigation: navigation,
      );
  }
}
