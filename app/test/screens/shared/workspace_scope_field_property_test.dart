import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/shared/scope_selection.dart';
import 'package:agent_orchestration/screens/shared/workspace_scope_field.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';

import '../../support/random_inputs.dart';
import 'support/scope_fields_scenes.dart';

const String _allWorkspacesHint = 'All workspaces unless you add some.';

List<String> _nameWorkspaces(
  ScopeCatalog catalog,
  List<WorkspaceId> workspaceIds,
) {
  final List<String> names = <String>[];
  for (final WorkspaceId workspaceId in workspaceIds) {
    names.add(catalog.nameOfWorkspace(workspaceId));
  }
  return names;
}

void main() {
  test('test_workspace_scope_field_property_keeps_every_field', () {
    final Random random = seededRandom(150201);

    for (final FieldsScene scene in generateFieldsScenes(random)) {
      final Key key = UniqueKey();

      final WorkspaceScopeField field = WorkspaceScopeField(
        key: key,
        catalog: scene.catalog,
        selection: scene.selection,
        onChanged: scene.changes.add,
      );

      expect(field.catalog, same(scene.catalog));
      expect(field.selection, same(scene.selection));
      expect(field.key, key);
      field.onChanged(scene.selection);
      expect(scene.changes.single, same(scene.selection));
    }
  });

  testWidgets('test_workspace_scope_field_property_shows_the_chosen_'
      'workspaces', (WidgetTester tester) async {
    final Random random = seededRandom(150202);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FieldsScene scene = await pumpRandomScopeField(
        tester,
        random,
        WorkspaceScopeField.new,
      );

      final List<String> expectedTags = _nameWorkspaces(
        scene.catalog,
        scene.selection.workspaceIds,
      );
      expect(readShownWorkspaceTags(tester), expectedTags);
      final FormFieldBlock block = tester.widget<FormFieldBlock>(
        find.byType(FormFieldBlock),
      );
      expect(block.label, scopeWorkspacesLabel);
      expect(block.hint, _allWorkspacesHint);
    }
  });

  testWidgets('test_workspace_scope_field_property_adding_reports_the_'
      'workspace_added', (WidgetTester tester) async {
    final Random random = seededRandom(150203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FieldsScene scene = await pumpRandomScopeField(
        tester,
        random,
        WorkspaceScopeField.new,
      );
      final String workspaceName = pickOne(
        random,
        scene.catalog.workspaces,
      ).name;
      final WorkspaceId workspaceId = scene.catalog.findWorkspaceId(
        workspaceName,
      );

      addFieldsTag(tester, scopeWorkspacesLabel, workspaceName);

      final ScopeSelection expected = scene.selection.withWorkspace(
        workspaceId,
        scene.catalog,
      );
      expect(scene.changes.single.workspaceIds, expected.workspaceIds);
      expect(scene.changes.single.projectIds, expected.projectIds);
    }
  });

  testWidgets('test_workspace_scope_field_property_removing_reports_the_'
      'workspace_removed', (WidgetTester tester) async {
    final Random random = seededRandom(150204);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final FieldsScene scene = await pumpRandomScopeField(
        tester,
        random,
        WorkspaceScopeField.new,
      );
      final List<WorkspaceId> chosenIds = scene.selection.workspaceIds;
      if (chosenIds.isEmpty) {
        expect(readShownWorkspaceTags(tester), isEmpty);
        continue;
      }
      final WorkspaceId removedId = pickOne(random, chosenIds);

      removeFieldsTag(
        tester,
        scopeWorkspacesLabel,
        scene.catalog.nameOfWorkspace(removedId),
      );

      expect(scene.changes.single.workspaceIds, isNot(contains(removedId)));
      expect(scene.changes.single.workspaceIds.length, chosenIds.length - 1);
    }
  });
}
