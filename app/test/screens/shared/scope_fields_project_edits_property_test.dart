import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/shared/scope_selection.dart';

import '../../support/random_inputs.dart';
import 'support/random_scope_selections.dart';
import 'support/scope_fields_scenes.dart';
import 'support/scope_tag_edit_rounds.dart';

void _expectProjectAppended(ProjectTagEdit edit) {
  expect(edit.scene.changes.single.projectIds, <ProjectId>[
    ...edit.scene.selection.projectIds,
    edit.projectId,
  ]);
}

void _expectChosenProjectsUnchanged(ProjectTagEdit edit) {
  expect(
    edit.scene.changes.single.projectIds,
    orderedEquals(edit.scene.selection.projectIds),
  );
}

void _expectWorkspacesKeptAfterAdding(ProjectTagEdit edit) {
  final ScopeSelection reported = edit.scene.changes.single;
  expect(
    reported.workspaceIds,
    orderedEquals(edit.scene.selection.workspaceIds),
  );
  expect(areProjectsWithinWorkspaces(reported, edit.scene.catalog), isTrue);
}

void _expectOnlyThatProjectRemoved(ProjectTagEdit edit) {
  expect(edit.scene.changes.single.projectIds, <ProjectId>[
    for (final ProjectId projectId in edit.scene.selection.projectIds)
      if (projectId != edit.projectId) projectId,
  ]);
}

void _expectWorkspacesKeptAfterRemoving(ProjectTagEdit edit) {
  expect(
    edit.scene.changes.single.workspaceIds,
    orderedEquals(edit.scene.selection.workspaceIds),
  );
}

void _expectRemovalReportedOnce(ProjectTagEdit edit) {
  expect(edit.scene.changes, hasLength(1));
  expect(edit.scene.selection.projectIds, contains(edit.projectId));
  expect(edit.tester.takeException(), isNull);
}

void main() {
  testWidgets('test_scope_fields_add_project_property_appends_the_project', (
    WidgetTester tester,
  ) async {
    await checkEachFreeProjectAddition(
      tester,
      seededRandom(112701),
      _expectProjectAppended,
    );
  });

  testWidgets(
    'test_scope_fields_add_project_property_chosen_project_stays_single',
    (WidgetTester tester) async {
      await checkEachChosenProjectEdit(
        tester,
        seededRandom(112702),
        editTag: addFieldsTag,
        check: _expectChosenProjectsUnchanged,
      );
    },
  );

  testWidgets('test_scope_fields_add_project_property_keeps_the_workspaces', (
    WidgetTester tester,
  ) async {
    await checkEachFreeProjectAddition(
      tester,
      seededRandom(112703),
      _expectWorkspacesKeptAfterAdding,
    );
  });

  testWidgets(
    'test_scope_fields_remove_project_property_removes_only_that_project',
    (WidgetTester tester) async {
      await checkEachChosenProjectEdit(
        tester,
        seededRandom(112704),
        editTag: removeFieldsTag,
        check: _expectOnlyThatProjectRemoved,
      );
    },
  );

  testWidgets(
    'test_scope_fields_remove_project_property_keeps_the_workspaces',
    (WidgetTester tester) async {
      await checkEachChosenProjectEdit(
        tester,
        seededRandom(112705),
        editTag: removeFieldsTag,
        check: _expectWorkspacesKeptAfterRemoving,
      );
    },
  );

  testWidgets(
    'test_scope_fields_remove_project_property_reports_exactly_once',
    (WidgetTester tester) async {
      await checkEachChosenProjectEdit(
        tester,
        seededRandom(112706),
        editTag: removeFieldsTag,
        check: _expectRemovalReportedOnce,
      );
    },
  );
}
