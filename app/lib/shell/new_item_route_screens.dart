import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/screens/new_items/draft_review.dart';
import 'package:agent_orchestration/screens/new_items/library_draft_reviews.dart';
import 'package:agent_orchestration/screens/new_items/new_item_screen.dart';
import 'package:agent_orchestration/screens/new_items/new_item_sources.dart';
import 'package:agent_orchestration/screens/new_items/work_draft_review.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/task_route_screens.dart';

String describeStartingProject(String projectName) {
  return 'the project $projectName';
}

String describeStartingWorkflow(String workflowName) {
  return 'the workflow $workflowName, which should do the work';
}

DraftKind findDraftKind(DraftableFormRoute formRoute) {
  return switch (formRoute) {
    NewTaskRoute() || NewWorkflowTaskRoute() => DraftKind.task,
    NewJobRoute() => DraftKind.job,
    NewSkillRoute() => DraftKind.skill,
    NewRuleRoute() => DraftKind.rule,
  };
}

String? _describeStartingPoint({
  required DraftableFormRoute formRoute,
  required AppDependencies dependencies,
}) {
  switch (formRoute) {
    case NewRuleRoute(presetProjectId: final ProjectId projectId):
      final String projectName = dependencies.projectRepository
          .findProject(projectId)
          .name;
      return describeStartingProject(projectName);
    case NewWorkflowTaskRoute(:final WorkflowId workflowId):
      final String workflowName = dependencies.workflowRepository
          .findWorkflow(workflowId)
          .name;
      return describeStartingWorkflow(workflowName);
    case NewTaskRoute() || NewJobRoute() || NewSkillRoute() || NewRuleRoute():
      return null;
  }
}

DraftReview _buildDraftReview({
  required DraftKind kind,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return switch (kind) {
    DraftKind.task || DraftKind.job => WorkDraftReview(
      kind: kind,
      buildOptions: (RunnerTarget chosenTarget) => buildTaskFormOptionsFor(
        dependencies: dependencies,
        chosenTarget: chosenTarget,
      ),
      taskRepository: dependencies.taskRepository,
      jobRepository: dependencies.jobRepository,
      navigation: navigation,
    ),
    DraftKind.skill => SkillDraftReview(
      skillRepository: dependencies.skillRepository,
      workspaceRepository: dependencies.workspaceRepository,
      projectRepository: dependencies.projectRepository,
      navigation: navigation,
    ),
    DraftKind.rule => RuleDraftReview(
      ruleRepository: dependencies.ruleRepository,
      workspaceRepository: dependencies.workspaceRepository,
      projectRepository: dependencies.projectRepository,
      navigation: navigation,
    ),
  };
}

Widget buildItemDraftingScreen({
  required ItemDraftingRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  final DraftableFormRoute formRoute = route.formRoute;
  final DraftKind kind = findDraftKind(formRoute);

  return NewItemScreen(
    kind: kind,
    startedFrom: _describeStartingPoint(
      formRoute: formRoute,
      dependencies: dependencies,
    ),
    sources: NewItemSources(
      itemDraftRepository: dependencies.itemDraftRepository,
      runnerRepository: dependencies.runnerRepository,
      deviceRepository: dependencies.deviceRepository,
    ),
    review: _buildDraftReview(
      kind: kind,
      dependencies: dependencies,
      navigation: navigation,
    ),
    formRoute: formRoute,
    navigation: navigation,
  );
}
