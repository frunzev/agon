import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/rules/scope_rules.dart';
import 'package:agent_orchestration/screens/shared/scope_selection.dart';

import '../../support/random_inputs.dart';
import '../../support/random_nowhere_scopes.dart';
import '../../support/sample_records.dart';
import '../../support/sample_scopes.dart';
import '../new_items/draft_record_fields.dart';

List<WorkspaceId> _listWorkspaceIds(WorkspaceScope workspaces) {
  switch (workspaces) {
    case AllWorkspaces():
      return const <WorkspaceId>[];
    case OnlyWorkspaces():
      return workspaces.workspaces;
  }
}

List<ProjectId> _listProjectIds(ProjectScope projects) {
  switch (projects) {
    case AllProjects():
      return const <ProjectId>[];
    case OnlyProjects():
      return projects.projects;
  }
}

bool _appliesToAnyGalleryPlace(Scope scope) {
  for (final WorkspaceId workspaceId in sampleWorkspaceIds) {
    for (final ProjectId projectId in sampleProjectIds) {
      final bool applies = doesScopeApply(
        scope: scope,
        workspaceId: workspaceId,
        projectId: projectId,
      );
      if (applies) {
        return true;
      }
    }
  }
  return false;
}

void main() {
  test('test_from_scope_property_keeps_a_scope_that_lists_no_place', () {
    final Random random = seededRandom(51301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Scope scope = randomScopeListingNoPlace(random);

      final Scope saved = ScopeSelection.fromScope(scope).toScope();

      expect(listsNoPlace(saved), isTrue);
      expect(describeScopeFields(saved), describeScopeFields(scope));
    }
  });

  test('test_from_scope_property_round_trips_every_scope', () {
    final Random random = seededRandom(51302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Scope scope = randomScopeOrNowhere(random);

      final Scope saved = ScopeSelection.fromScope(scope).toScope();

      expect(describeScopeFields(saved), describeScopeFields(scope));
    }
  });

  test('test_from_scope_property_listed_ids_become_the_tags', () {
    final Random random = seededRandom(51303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Scope scope = randomScopeOrNowhere(random);

      final ScopeSelection selection = ScopeSelection.fromScope(scope);

      expect(selection.workspaceIds, _listWorkspaceIds(scope.workspaces));
      expect(selection.projectIds, _listProjectIds(scope.projects));
    }
  });

  test('test_to_scope_property_never_widens_a_scope_that_lists_no_place', () {
    final Random random = seededRandom(51304);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Scope scope = randomScopeListingNoPlace(random);

      final Scope saved = ScopeSelection.fromScope(scope).toScope();

      expect(_appliesToAnyGalleryPlace(saved), isFalse);
    }
  });

  test('test_to_scope_property_is_idempotent_through_from_scope', () {
    final Random random = seededRandom(51305);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Scope firstSave = ScopeSelection.fromScope(
        randomScopeOrNowhere(random),
      ).toScope();

      final Scope secondSave = ScopeSelection.fromScope(firstSave).toScope();

      expect(describeScopeFields(secondSave), describeScopeFields(firstSave));
    }
  });

  test('test_to_scope_property_chosen_tags_always_name_some_place', () {
    final Random random = seededRandom(51306);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScopeSelection chosen = ScopeSelection(
        workspaceIds: pickSome(random, sampleWorkspaceIds),
        projectIds: pickSome(random, sampleProjectIds),
      );

      final Scope saved = chosen.toScope();

      expect(listsNoPlace(saved), isFalse);
    }
  });
}
