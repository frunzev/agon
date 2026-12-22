import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_field.dart';

import '../../support/random_inputs.dart';
import '../../support/random_scope_catalogs.dart';
import '../../support/sample_scopes.dart';
import '../shared/support/scope_fields_scenes.dart';

typedef AvailabilityScene = ({
  ScopeCatalog catalog,
  WorkspaceScope availability,
  List<WorkspaceScope> changes,
});

WorkspaceScope _randomAvailabilityIn(Random random, ScopeCatalog catalog) {
  final List<WorkspaceId> chosenIds = pickSome(
    random,
    listCatalogWorkspaceIds(catalog),
  );
  if (chosenIds.isEmpty) {
    return const AllWorkspaces();
  }
  return OnlyWorkspaces(chosenIds);
}

List<WorkspaceId> _listChosenIds(WorkspaceScope availability) {
  return switch (availability) {
    AllWorkspaces() => const <WorkspaceId>[],
    OnlyWorkspaces(:final List<WorkspaceId> workspaces) => workspaces,
  };
}

Future<AvailabilityScene> _pumpRandomAvailabilityField(
  WidgetTester tester,
  Random random,
) async {
  final ScopeCatalog catalog = randomScopeCatalog(random);
  final WorkspaceScope availability = _randomAvailabilityIn(random, catalog);
  final List<WorkspaceScope> changes = <WorkspaceScope>[];
  await pumpFieldAtRandomWidth(
    tester,
    random,
    WorkflowAvailabilityField(
      workspaces: catalog.workspaces,
      availability: availability,
      onChanged: changes.add,
    ),
  );
  return (catalog: catalog, availability: availability, changes: changes);
}

void main() {
  test('test_workflow_availability_field_property_keeps_every_field', () {
    final Random random = seededRandom(150301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScopeCatalog catalog = randomScopeCatalog(random);
      final WorkspaceScope availability = _randomAvailabilityIn(
        random,
        catalog,
      );
      final List<WorkspaceScope> changes = <WorkspaceScope>[];
      final Key key = ValueKey<int>(i);

      final WorkflowAvailabilityField field = WorkflowAvailabilityField(
        key: key,
        workspaces: catalog.workspaces,
        availability: availability,
        onChanged: changes.add,
      );

      expect(field.workspaces, same(catalog.workspaces));
      expect(field.availability, same(availability));
      expect(field.key, key);
      field.onChanged(availability);
      expect(changes.single, same(availability));
    }
  });

  testWidgets('test_workflow_availability_field_property_names_each_'
      'chosen_workspace', (WidgetTester tester) async {
    final Random random = seededRandom(150302);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AvailabilityScene scene = await _pumpRandomAvailabilityField(
        tester,
        random,
      );

      final List<String> expectedTags = <String>[
        for (final WorkspaceId workspaceId in _listChosenIds(
          scene.availability,
        ))
          scene.catalog.nameOfWorkspace(workspaceId),
      ];
      expect(readShownWorkspaceTags(tester), expectedTags);
    }
  });

  testWidgets('test_workflow_availability_field_property_adding_limits_to_'
      'the_chosen_workspaces', (WidgetTester tester) async {
    final Random random = seededRandom(150303);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AvailabilityScene scene = await _pumpRandomAvailabilityField(
        tester,
        random,
      );
      final String addedName = pickOne(random, scene.catalog.workspaces).name;
      final WorkspaceId addedId = scene.catalog.findWorkspaceId(addedName);

      addFieldsTag(tester, scopeWorkspacesLabel, addedName);

      final List<WorkspaceId> expectedIds = <WorkspaceId>[
        ..._listChosenIds(scene.availability),
        if (!_listChosenIds(scene.availability).contains(addedId)) addedId,
      ];
      final WorkspaceScope reported = scene.changes.single;
      expect(reported, isA<OnlyWorkspaces>());
      expect(_listChosenIds(reported), expectedIds);
    }
  });

  testWidgets('test_workflow_availability_field_property_removing_every_'
      'workspace_makes_it_available_everywhere', (WidgetTester tester) async {
    final Random random = seededRandom(150304);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScopeCatalog catalog = randomScopeCatalog(random);
      final String onlyName = pickOne(random, catalog.workspaces).name;
      final WorkspaceId onlyId = catalog.findWorkspaceId(onlyName);
      final List<WorkspaceScope> changes = <WorkspaceScope>[];
      await pumpFieldAtRandomWidth(
        tester,
        random,
        WorkflowAvailabilityField(
          workspaces: catalog.workspaces,
          availability: OnlyWorkspaces(<WorkspaceId>[onlyId]),
          onChanged: changes.add,
        ),
      );

      removeFieldsTag(tester, scopeWorkspacesLabel, onlyName);

      expect(changes.single, isA<AllWorkspaces>());
    }
  });
}
