import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/shell/new_item_route_screens.dart';
import 'package:agent_orchestration/shell/route_records.dart';

import '../support/random_inputs.dart';

const Map<DraftKind, AppSection> _kindSections = <DraftKind, AppSection>{
  DraftKind.task: AppSection.tasks,
  DraftKind.job: AppSection.jobs,
  DraftKind.skill: AppSection.skills,
  DraftKind.rule: AppSection.rules,
};

const List<ProjectId> _projectIds = <ProjectId>[
  GalleryProjectIds.acmeApp,
  GalleryProjectIds.docs,
  ProjectId('project-nowhere'),
];

const List<WorkflowId> _workflowIds = <WorkflowId>[
  GalleryWorkflowIds.release,
  GalleryWorkflowIds.nightlyTests,
  WorkflowId('workflow-nowhere'),
];

DraftableFormRoute _randomFormRoute(Random random) {
  return pickOne(random, <DraftableFormRoute>[
    const NewTaskRoute(),
    const NewJobRoute(),
    const NewSkillRoute(),
    const NewRuleRoute(presetProjectId: null),
    NewRuleRoute(presetProjectId: pickOne(random, _projectIds)),
    NewWorkflowTaskRoute(pickOne(random, _workflowIds)),
  ]);
}

DraftKind _expectedKind(DraftableFormRoute formRoute) {
  return switch (formRoute) {
    NewTaskRoute() || NewWorkflowTaskRoute() => DraftKind.task,
    NewJobRoute() => DraftKind.job,
    NewSkillRoute() => DraftKind.skill,
    NewRuleRoute() => DraftKind.rule,
  };
}

void main() {
  test('test_item_drafting_route_property_equal_exactly_when_forms_equal', () {
    final Random random = seededRandom(58001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DraftableFormRoute first = _randomFormRoute(random);
      final DraftableFormRoute second = _randomFormRoute(random);

      final ItemDraftingRoute firstDrafting = ItemDraftingRoute(first);
      final ItemDraftingRoute secondDrafting = ItemDraftingRoute(second);

      expect(firstDrafting == secondDrafting, first == second);
      if (first == second) {
        expect(firstDrafting.hashCode, secondDrafting.hashCode);
      }
      expect(firstDrafting, isNot(equals(first)));
    }
  });

  test('test_item_drafting_route_property_lives_in_its_form_section', () {
    final Random random = seededRandom(58002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DraftableFormRoute formRoute = _randomFormRoute(random);

      final ItemDraftingRoute drafting = ItemDraftingRoute(formRoute);

      expect(drafting.section, formRoute.section);
      expect(drafting.formRoute, same(formRoute));
    }
  });

  test('test_find_draft_kind_property_matches_the_form_and_its_section', () {
    final Random random = seededRandom(58003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DraftableFormRoute formRoute = _randomFormRoute(random);

      final DraftKind kind = findDraftKind(formRoute);

      expect(kind, _expectedKind(formRoute));
      expect(_kindSections[kind], formRoute.section);
    }
  });

  test('test_is_route_record_missing_property_drafting_follows_its_form', () {
    final Random random = seededRandom(58004);
    final AppDependencies dependencies = buildGalleryDependencies();

    for (int i = 0; i < propertyIterations; i += 1) {
      final DraftableFormRoute formRoute = _randomFormRoute(random);

      final bool isDraftingMissing = isRouteRecordMissing(
        route: ItemDraftingRoute(formRoute),
        dependencies: dependencies,
      );

      expect(
        isDraftingMissing,
        isRouteRecordMissing(route: formRoute, dependencies: dependencies),
        reason: '$formRoute',
      );
    }
  });
}
