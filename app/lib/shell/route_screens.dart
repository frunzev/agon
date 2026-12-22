import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/screens/workflows/new_workflow_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/shell/device_route_screens.dart';
import 'package:agent_orchestration/shell/library_route_screens.dart';
import 'package:agent_orchestration/shell/new_item_route_screens.dart';
import 'package:agent_orchestration/shell/project_route_screens.dart';
import 'package:agent_orchestration/shell/section_route_screens.dart';
import 'package:agent_orchestration/shell/task_route_screens.dart';
import 'package:agent_orchestration/shell/workflow_route_screens.dart';
import 'package:agent_orchestration/windows/run_window_opener.dart';

bool _startsNewWork(AppRoute route) {
  if (route is ItemDraftingRoute) {
    return _startsNewWork(route.formRoute);
  }
  return route is NewTaskRoute ||
      route is NewJobRoute ||
      route is NewWorkflowTaskRoute;
}

Widget buildRouteScreen({
  required AppRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
  required RunWindowOpener? runWindowOpener,
}) {
  if (!_startsNewWork(route)) {
    return _buildScreenForRoute(
      route: route,
      dependencies: dependencies,
      navigation: navigation,
      runWindowOpener: runWindowOpener,
    );
  }

  return buildFirstProjectGate(
    section: route.section,
    dependencies: dependencies,
    navigation: navigation,
    buildWork: (BuildContext _) => _buildScreenForRoute(
      route: route,
      dependencies: dependencies,
      navigation: navigation,
      runWindowOpener: runWindowOpener,
    ),
  );
}

Widget _buildScreenForRoute({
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
    case NewTaskRoute():
      return buildTaskFormScreen(
        existingTask: null,
        draftingRoute: ItemDraftingRoute(route),
        dependencies: dependencies,
        navigation: navigation,
      );
    case EditTaskRoute():
      return buildTaskFormScreen(
        existingTask: dependencies.taskRepository.findTask(route.taskId),
        draftingRoute: null,
        dependencies: dependencies,
        navigation: navigation,
      );
    case TaskRunRoute():
      return buildRunApprovalPrompts(
        runId: route.runId,
        dependencies: dependencies,
        child: buildTaskRunScreen(
          runId: route.runId,
          dependencies: dependencies,
          navigation: navigation,
          runWindowOpener: runWindowOpener,
        ),
      );
    case NewJobRoute():
      return buildJobFormScreen(
        existingJob: null,
        draftingRoute: ItemDraftingRoute(route),
        dependencies: dependencies,
        navigation: navigation,
      );
    case EditJobRoute():
      return buildJobFormScreen(
        existingJob: dependencies.jobRepository.findJob(route.jobId),
        draftingRoute: null,
        dependencies: dependencies,
        navigation: navigation,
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
    case NewProjectRoute():
      return buildNewProjectScreen(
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
    case RepositoryFileRoute():
      return buildRepositoryFileScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case NewWorkflowRoute():
      return buildManualWorkflowScreen(
        dependencies: dependencies,
        navigation: navigation,
      );
    case WorkflowRequestRoute():
      return NewWorkflowScreen(navigation: navigation);
    case WorkflowDraftingRoute():
      return buildWorkflowDraftingScreen(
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
    case WorkflowBuilderRoute():
      return buildWorkflowBuilderScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case NewWorkflowTaskRoute():
      return buildWorkflowTaskFormScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case NewSkillRoute():
      return buildSkillFormScreen(
        existingSkill: null,
        draftingRoute: ItemDraftingRoute(route),
        dependencies: dependencies,
        navigation: navigation,
      );
    case SkillDetailRoute():
      return buildSkillDetailScreen(
        route: route,
        dependencies: dependencies,
        navigation: navigation,
      );
    case EditSkillRoute():
      return buildSkillFormScreen(
        existingSkill: dependencies.skillRepository.findSkill(route.skillId),
        draftingRoute: null,
        dependencies: dependencies,
        navigation: navigation,
      );
    case NewRuleRoute():
      return buildRuleFormScreen(
        existingRule: null,
        presetProjectId: route.presetProjectId,
        draftingRoute: ItemDraftingRoute(route),
        dependencies: dependencies,
        navigation: navigation,
      );
    case ItemDraftingRoute():
      return buildItemDraftingScreen(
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
    case EditRuleRoute():
      return buildRuleFormScreen(
        existingRule: dependencies.ruleRepository.findRule(route.ruleId),
        presetProjectId: null,
        draftingRoute: null,
        dependencies: dependencies,
        navigation: navigation,
      );
    case RunnerDetailRoute():
      return buildRunnerDetailScreen(
        route: route,
        dependencies: dependencies,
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
