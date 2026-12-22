import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_editor.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_field.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_link.dart';

import '../../support/random_inputs.dart';
import '../../support/random_scope_catalogs.dart';
import '../../support/sample_scopes.dart';

typedef _EditorBuilder = WorkflowAvailabilityEditor Function({
  required List<Workspace> workspaces,
  required WorkspaceScope availability,
  required ValueChanged<WorkspaceScope> onChanged,
});

const List<_EditorBuilder> _editorBuilders = <_EditorBuilder>[
  WorkflowAvailabilityField.new,
  WorkflowAvailabilityLink.new,
];

void main() {
  test('test_workflow_availability_editor_property_every_editor_keeps_the_'
      'choice_it_was_given', () {
    final Random random = seededRandom(150701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _EditorBuilder buildEditor = pickOne(random, _editorBuilders);
      final ScopeCatalog catalog = randomScopeCatalog(random);
      final WorkspaceScope givenAvailability = randomWorkspaceScope(random);
      final List<WorkspaceScope> reportedAvailabilities = <WorkspaceScope>[];

      final WorkflowAvailabilityEditor editor = buildEditor(
        workspaces: catalog.workspaces,
        availability: givenAvailability,
        onChanged: reportedAvailabilities.add,
      );
      editor.onChanged(givenAvailability);

      expect(editor.workspaces, same(catalog.workspaces));
      expect(editor.availability, same(givenAvailability));
      expect(reportedAvailabilities, <WorkspaceScope>[givenAvailability]);
    }
  });
}
