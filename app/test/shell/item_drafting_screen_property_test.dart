import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/new_items/library_draft_reviews.dart';
import 'package:agent_orchestration/screens/new_items/new_item_screen.dart';
import 'package:agent_orchestration/screens/new_items/work_draft_review.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/new_item_route_screens.dart';

import '../support/random_inputs.dart';

DraftableFormRoute _randomFormRoute(
  Random random,
  AppDependencies dependencies,
) {
  final List<Project> projects = dependencies.projectRepository.listProjects(
    dependencies.workspaceRepository.currentWorkspace().id,
  );
  final List<Workflow> workflows = dependencies.workflowRepository
      .listWorkflows();
  return pickOne(random, <DraftableFormRoute>[
    const NewTaskRoute(),
    const NewJobRoute(),
    const NewSkillRoute(),
    const NewRuleRoute(presetProjectId: null),
    NewRuleRoute(presetProjectId: pickOne(random, projects).id),
    NewWorkflowTaskRoute(pickOne(random, workflows).id),
  ]);
}

NewItemScreen _buildDraftingScreen(
  AppDependencies dependencies,
  DraftableFormRoute formRoute,
) {
  final AppNavigation navigation = AppNavigation(
    initialRoute: SectionRoute(formRoute.section),
  );
  return buildItemDraftingScreen(
    route: ItemDraftingRoute(formRoute),
    dependencies: dependencies,
    navigation: navigation,
  ) as NewItemScreen;
}

String? _findPresetName(
  AppDependencies dependencies,
  DraftableFormRoute formRoute,
) {
  switch (formRoute) {
    case NewRuleRoute(presetProjectId: final ProjectId projectId):
      return dependencies.projectRepository.findProject(projectId).name;
    case NewWorkflowTaskRoute(:final WorkflowId workflowId):
      return dependencies.workflowRepository.findWorkflow(workflowId).name;
    case NewTaskRoute() || NewJobRoute() || NewSkillRoute() || NewRuleRoute():
      return null;
  }
}

typedef _DraftingScreenCase = ({
  DraftableFormRoute formRoute,
  NewItemScreen screen,
});

List<_DraftingScreenCase> _buildRandomDraftingScreens(
  Random random,
  AppDependencies dependencies,
) {
  final List<_DraftingScreenCase> cases = <_DraftingScreenCase>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    final DraftableFormRoute formRoute = _randomFormRoute(
      random,
      dependencies,
    );
    final NewItemScreen screen = _buildDraftingScreen(dependencies, formRoute);
    cases.add((formRoute: formRoute, screen: screen));
  }
  return cases;
}

void main() {
  test('test_build_item_drafting_screen_property_keeps_kind_and_form', () {
    final Random random = seededRandom(58101);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final (:DraftableFormRoute formRoute, :NewItemScreen screen)
        in _buildRandomDraftingScreens(random, dependencies)) {
      expect(screen.kind, findDraftKind(formRoute));
      expect(screen.formRoute, same(formRoute));
    }
  });

  test('test_build_item_drafting_screen_property_names_its_preset', () {
    final Random random = seededRandom(58102);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final (:DraftableFormRoute formRoute, :NewItemScreen screen)
        in _buildRandomDraftingScreens(random, dependencies)) {
      final String? startedFrom = screen.startedFrom;

      final String? presetName = _findPresetName(dependencies, formRoute);
      if (presetName == null) {
        expect(startedFrom, isNull, reason: '$formRoute');
      } else {
        expect(startedFrom, contains(presetName));
      }
    }
  });

  test('test_build_item_drafting_screen_property_review_fits_the_kind', () {
    final Random random = seededRandom(58103);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (final (:DraftableFormRoute formRoute, :NewItemScreen screen)
        in _buildRandomDraftingScreens(random, dependencies)) {
      final Matcher expectedReview = switch (findDraftKind(formRoute)) {
        DraftKind.task || DraftKind.job => isA<WorkDraftReview>(),
        DraftKind.skill => isA<SkillDraftReview>(),
        DraftKind.rule => isA<RuleDraftReview>(),
      };
      expect(screen.review, expectedReview);
      if (screen.review is WorkDraftReview) {
        final WorkDraftReview review = screen.review as WorkDraftReview;
        expect(review.kind, screen.kind);
      }
    }
  });
}
