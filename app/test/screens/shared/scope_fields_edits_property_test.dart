import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/shared/scope_fields.dart';
import 'package:agent_orchestration/screens/shared/scope_selection.dart';
import 'package:agent_orchestration/widgets/forms/tag_input_field.dart';

import '../../support/random_inputs.dart';
import 'support/random_scope_selections.dart';
import 'support/scope_fields_scenes.dart';
import 'support/scope_tag_edit_rounds.dart';

String _pickWorkspaceName(Random random, ScopeCatalog catalog) {
  return pickOne(random, catalog.workspaces).name;
}

void _expectWorkspaceReportedGone(FieldsScene scene, WorkspaceId removedId) {
  expect(scene.changes.single.workspaceIds, <WorkspaceId>[
    for (final WorkspaceId workspaceId in scene.selection.workspaceIds)
      if (workspaceId != removedId) workspaceId,
  ]);
}

void _expectProjectsInsideWorkspaces(
  FieldsScene scene,
  WorkspaceId removedId,
) {
  final ScopeSelection reported = scene.changes.single;
  expect(areProjectsWithinWorkspaces(reported, scene.catalog), isTrue);
}

void _expectRemovalReportedOnce(FieldsScene scene, WorkspaceId removedId) {
  expect(scene.changes, hasLength(1));
  expect(scene.selection.workspaceIds, contains(removedId));
}

void main() {
  test('test_scope_fields_property_keeps_every_field', () {
    final Random random = seededRandom(112601);

    for (final FieldsScene scene in generateFieldsScenes(random)) {
      final Key key = UniqueKey();

      final ScopeFields fields = ScopeFields(
        key: key,
        catalog: scene.catalog,
        selection: scene.selection,
        onChanged: scene.changes.add,
      );

      expect(fields.catalog, same(scene.catalog));
      expect(fields.selection, same(scene.selection));
      expect(fields.key, key);
      fields.onChanged(scene.selection);
      expect(scene.changes.single, same(scene.selection));
    }
  });

  testWidgets('test_scope_fields_property_shows_the_chosen_tags', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(112602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FieldsScene scene = await pumpRandomScopeFields(tester, random);

      expect(readShownWorkspaceTags(tester), <String>[
        for (final WorkspaceId workspaceId in scene.selection.workspaceIds)
          scene.catalog.nameOfWorkspace(workspaceId),
      ]);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_scope_fields_property_suggests_projects_of_workspaces', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(112603);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FieldsScene scene = await pumpRandomScopeFields(tester, random);

      final TagInputField projects = tester.widget<TagInputField>(
        findInScopeField(scopeProjectsLabel, TagInputField),
      );
      expect(projects.suggestions, <String>[
        for (final Project project in scene.catalog.listProjectsIn(
          scene.selection.workspaceIds,
        ))
          project.name,
      ]);
      expect(scene.changes, isEmpty);
    }
  });

  testWidgets(
    'test_scope_fields_add_workspace_property_reports_the_added_workspace',
    (WidgetTester tester) async {
      final Random random = seededRandom(112604);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final FieldsScene scene = await pumpRandomScopeFields(tester, random);
        final String name = _pickWorkspaceName(random, scene.catalog);

        addFieldsTag(tester, scopeWorkspacesLabel, name);

        final ScopeSelection reported = scene.changes.single;
        final WorkspaceId addedId = scene.catalog.findWorkspaceId(name);
        expect(reported.workspaceIds, contains(addedId));
        expect(reported.workspaceIds.toSet(), <WorkspaceId>{
          ...scene.selection.workspaceIds,
          addedId,
        });
      }
    },
  );

  testWidgets(
    'test_scope_fields_add_workspace_property_keeps_projects_inside',
    (WidgetTester tester) async {
      final Random random = seededRandom(112605);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final FieldsScene scene = await pumpRandomScopeFields(tester, random);

        addFieldsTag(
          tester,
          scopeWorkspacesLabel,
          _pickWorkspaceName(random, scene.catalog),
        );

        final ScopeSelection reported = scene.changes.single;
        expect(areProjectsWithinWorkspaces(reported, scene.catalog), isTrue);
        expect(
          isInOrderWithin(reported.projectIds, scene.selection.projectIds),
          isTrue,
        );
      }
    },
  );

  testWidgets(
    'test_scope_fields_add_workspace_property_leaves_the_given_selection',
    (WidgetTester tester) async {
      final Random random = seededRandom(112606);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final FieldsScene scene = await pumpRandomScopeFields(tester, random);
        final List<WorkspaceId> before = List<WorkspaceId>.of(
          scene.selection.workspaceIds,
        );

        addFieldsTag(
          tester,
          scopeWorkspacesLabel,
          _pickWorkspaceName(random, scene.catalog),
        );

        expect(scene.selection.workspaceIds, orderedEquals(before));
        expect(scene.changes, hasLength(1));
      }
    },
  );

  testWidgets('test_scope_fields_remove_workspace_property_reports_it_gone', (
    WidgetTester tester,
  ) async {
    await checkEachChosenWorkspaceRemoval(
      tester,
      seededRandom(112607),
      _expectWorkspaceReportedGone,
    );
  });

  testWidgets(
    'test_scope_fields_remove_workspace_property_keeps_projects_inside',
    (WidgetTester tester) async {
      await checkEachChosenWorkspaceRemoval(
        tester,
        seededRandom(112608),
        _expectProjectsInsideWorkspaces,
      );
    },
  );

  testWidgets(
    'test_scope_fields_remove_workspace_property_reports_exactly_once',
    (WidgetTester tester) async {
      await checkEachChosenWorkspaceRemoval(
        tester,
        seededRandom(112609),
        _expectRemovalReportedOnce,
      );
    },
  );
}
