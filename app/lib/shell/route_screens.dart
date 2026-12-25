import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/agon/agon_work_screen.dart';
import 'package:agent_orchestration/screens/task_run/task_run_screen.dart';
import 'package:agent_orchestration/screens/tasks/task_ready_screen.dart';
import 'package:agent_orchestration/screens/terminals/runner_terminal_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/shell/device_route_screens.dart';
import 'package:agent_orchestration/shell/library_route_screens.dart';
import 'package:agent_orchestration/shell/project_route_screens.dart';
import 'package:agent_orchestration/shell/section_route_screens.dart';
import 'package:agent_orchestration/shell/task_route_screens.dart';
import 'package:agent_orchestration/shell/workflow_route_screens.dart';
import 'package:agent_orchestration/windows/run_window_opener.dart';

Widget buildRouteScreen({
  required AppRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
  required RunWindowOpener? runWindowOpener,
}) {
  switch (route) {
    case SectionRoute(:final AppSection section):
      return buildSectionScreen(
        section: section,
        dependencies: dependencies,
        navigation: navigation,
      );
    case TaskDetailRoute(:final TaskId taskId):
      return TaskReadyScreen(
        taskId: taskId,
        dependencies: dependencies,
        navigation: navigation,
      );
    case JobDetailRoute(:final TaskId jobId):
      return buildJobDetailScreen(
        jobId: jobId,
        dependencies: dependencies,
        navigation: navigation,
      );
    case AgonWorkRoute():
      return AgonWorkScreen(
        stage: dependencies.agonStage,
        deviceRepository: dependencies.deviceRepository,
        agentCatalogRepository: dependencies.agentCatalogRepository,
        navigation: navigation,
      );
    case TaskRunRoute():
      return TaskRunScreen(
        key: ValueKey<RunId>(route.runId),
        runId: route.runId,
        dependencies: dependencies,
        navigation: navigation,
        runWindowOpener: runWindowOpener,
      );
    case WorkflowChangeRoute():
      return buildWorkflowChangeScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case WorkspaceSwitcherRoute():
      return buildWorkspaceSwitcherScreen(
        dependencies: dependencies,
        navigation: navigation,
      );
    case ProjectRoute():
      return buildProjectScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case ProjectFilesRoute():
      return buildProjectFilesScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case ProjectRequirementsRoute():
      return buildProjectRequirementsScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case ProjectRulesRoute():
      return buildProjectRulesScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case RepositoryFileRoute():
      return buildRepositoryFileScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case WorkflowDetailRoute():
      return buildWorkflowDetailScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case SkillDetailRoute():
      return buildSkillDetailScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case RuleDetailRoute():
      return buildRuleDetailScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case RunnerDetailRoute():
      return buildRunnerDetailScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case RunnerTerminalRoute(:final DeviceId runnerId):
      return RunnerTerminalScreen(
        key: ValueKey<DeviceId>(runnerId),
        runnerId: runnerId,
        terminalRepository: dependencies.terminalRepository,
        deviceRepository: dependencies.deviceRepository,
        navigation: navigation,
      );
    case PairingCodeRoute():
      return buildPairingCodeScreen(
        dependencies: dependencies,
        navigation: navigation,
      );
    case PairingApprovalRoute():
      return buildPairingApprovalScreen(
        dependencies: dependencies,
        navigation: navigation,
      );
    case SetupRoute():
      return buildSetupScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
  }
}
