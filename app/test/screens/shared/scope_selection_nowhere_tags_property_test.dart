import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/screens/shared/scope_selection.dart';

import '../../support/random_inputs.dart';
import '../../support/random_nowhere_scopes.dart';
import '../../support/sample_records.dart';
import '../../support/sample_scopes.dart';
import '../new_items/draft_record_fields.dart';

List<Object?> _describeShownTags(ScopeSelection selection) {
  final ScopeSelection shownTags = ScopeSelection(
    workspaceIds: selection.workspaceIds,
    projectIds: selection.projectIds,
  );
  return describeScopeFields(shownTags.toScope());
}

typedef _RemovedWorkspace = ({
  ScopeSelection before,
  WorkspaceId removed,
  ScopeSelection after,
});

_RemovedWorkspace? _removeRandomWorkspace(Random random) {
  final ScopeSelection before = ScopeSelection.fromScope(
    randomScopeOrNowhere(random),
  );
  if (before.workspaceIds.isEmpty) {
    return null;
  }
  final WorkspaceId removed = pickOne(random, before.workspaceIds);
  final ScopeSelection after = before.withoutWorkspace(
    removed,
    galleryCatalog,
  );
  return (before: before, removed: removed, after: after);
}

void main() {
  test(
    'test_without_workspace_property_unlisted_workspace_changes_nothing',
    () {
      final Random random = seededRandom(51307);

      for (int i = 0; i < propertyIterations; i += 1) {
        final Scope scope = randomScopeOrNowhere(random);
        final ScopeSelection before = ScopeSelection.fromScope(scope);
        final WorkspaceId unlisted = WorkspaceId(randomText(random));
        if (before.workspaceIds.contains(unlisted)) {
          continue;
        }

        final ScopeSelection after = before.withoutWorkspace(
          unlisted,
          galleryCatalog,
        );

        expect(
          describeScopeFields(after.toScope()),
          describeScopeFields(scope),
        );
      }
    },
  );

  test('test_without_workspace_property_saves_what_the_tags_show', () {
    final Random random = seededRandom(51308);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _RemovedWorkspace? removal = _removeRandomWorkspace(random);
      if (removal == null) {
        continue;
      }

      expect(removal.after.workspaceIds, isNot(contains(removal.removed)));
      expect(
        describeScopeFields(removal.after.toScope()),
        _describeShownTags(removal.after),
      );
    }
  });

  test(
    'test_without_workspace_property_keeps_projects_of_kept_workspaces',
    () {
      final Random random = seededRandom(51309);

      for (int i = 0; i < propertyIterations; i += 1) {
        final _RemovedWorkspace? removal = _removeRandomWorkspace(random);
        if (removal == null) {
          continue;
        }
        final List<Project> allowedProjects = galleryCatalog.listProjectsIn(
          removal.after.workspaceIds,
        );
        final Set<ProjectId> allowed = <ProjectId>{
          for (final Project project in allowedProjects) project.id,
        };

        for (final ProjectId projectId in removal.after.projectIds) {
          expect(allowed, contains(projectId));
          expect(removal.before.projectIds, contains(projectId));
        }
      }
    },
  );

  test('test_without_project_property_unlisted_project_changes_nothing', () {
    final Random random = seededRandom(51310);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Scope scope = randomScopeOrNowhere(random);
      final ScopeSelection before = ScopeSelection.fromScope(scope);
      final ProjectId unlisted = ProjectId(randomText(random));
      if (before.projectIds.contains(unlisted)) {
        continue;
      }

      final ScopeSelection after = before.withoutProject(unlisted);

      expect(describeScopeFields(after.toScope()), describeScopeFields(scope));
    }
  });

  test('test_without_project_property_saves_what_the_tags_show', () {
    final Random random = seededRandom(51311);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScopeSelection before = ScopeSelection.fromScope(
        randomScopeOrNowhere(random),
      );
      if (before.projectIds.isEmpty) {
        continue;
      }
      final ProjectId removed = pickOne(random, before.projectIds);

      final ScopeSelection after = before.withoutProject(removed);

      expect(after.projectIds, isNot(contains(removed)));
      expect(describeScopeFields(after.toScope()), _describeShownTags(after));
    }
  });

  test('test_without_project_property_leaves_the_workspaces_alone', () {
    final Random random = seededRandom(51312);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScopeSelection before = ScopeSelection.fromScope(
        randomScopeOrNowhere(random),
      );
      final ProjectId removed = pickOne(random, sampleProjectIds);

      final ScopeSelection after = before.withoutProject(removed);

      expect(after.workspaceIds, before.workspaceIds);
    }
  });

  test(
    'test_with_workspace_property_a_new_workspace_saves_the_tags_shown',
    () {
      final Random random = seededRandom(51313);

      for (int i = 0; i < propertyIterations; i += 1) {
        final ScopeSelection before = ScopeSelection.fromScope(
          randomScopeListingNoPlace(random),
        );
        final WorkspaceId added = pickOne(random, sampleWorkspaceIds);

        final ScopeSelection after = before.withWorkspace(
          added,
          galleryCatalog,
        );

        if (before.workspaceIds.contains(added)) {
          expect(
            describeScopeFields(after.toScope()),
            describeScopeFields(before.toScope()),
          );
        } else {
          expect(
            describeScopeFields(after.toScope()),
            _describeShownTags(after),
          );
        }
      }
    },
  );
}
