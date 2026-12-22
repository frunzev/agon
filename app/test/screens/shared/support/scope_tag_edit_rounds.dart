import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';

import '../../../support/random_inputs.dart';
import 'random_scope_selections.dart';
import 'scope_fields_scenes.dart';

const int _roundsPerEditCheck = widgetPropertyIterations * 2;

typedef ScopeTagEdit = void Function(
  WidgetTester tester,
  String label,
  String name,
);

typedef WorkspaceEditCheck = void Function(
  FieldsScene scene,
  WorkspaceId workspaceId,
);

typedef ProjectTagEdit = ({
  WidgetTester tester,
  FieldsScene scene,
  ProjectId projectId,
});

typedef ProjectEditCheck = void Function(ProjectTagEdit edit);

List<ProjectId> listFreeProjectIds(FieldsScene scene) {
  return <ProjectId>[
    for (final ProjectId projectId in listAllowedProjectIds(
      scene.catalog,
      scene.selection.workspaceIds,
    ))
      if (!scene.selection.projectIds.contains(projectId)) projectId,
  ];
}

Future<void> checkEachChosenWorkspaceRemoval(
  WidgetTester tester,
  Random random,
  WorkspaceEditCheck check,
) async {
  for (int i = 0; i < _roundsPerEditCheck; i += 1) {
    final FieldsScene scene = await pumpRandomScopeFields(tester, random);
    if (scene.selection.workspaceIds.isEmpty) {
      continue;
    }

    final WorkspaceId removedId = pickOne(
      random,
      scene.selection.workspaceIds,
    );
    final String removedName = scene.catalog.nameOfWorkspace(removedId);
    removeFieldsTag(tester, scopeWorkspacesLabel, removedName);
    check(scene, removedId);
  }
}

Future<void> checkEachChosenProjectEdit(
  WidgetTester tester,
  Random random, {
  required ScopeTagEdit editTag,
  required ProjectEditCheck check,
}) async {
  for (int i = 0; i < _roundsPerEditCheck; i += 1) {
    final FieldsScene scene = await pumpRandomScopeFields(tester, random);
    if (scene.selection.projectIds.isEmpty) {
      continue;
    }

    final ProjectId editedId = pickOne(random, scene.selection.projectIds);
    editTag(tester, scopeProjectsLabel, scene.catalog.nameOfProject(editedId));
    check((tester: tester, scene: scene, projectId: editedId));
  }
}

Future<void> checkEachFreeProjectAddition(
  WidgetTester tester,
  Random random,
  ProjectEditCheck check,
) async {
  for (int i = 0; i < _roundsPerEditCheck; i += 1) {
    final FieldsScene scene = await pumpRandomScopeFields(tester, random);
    final List<ProjectId> free = listFreeProjectIds(scene);
    if (free.isEmpty) {
      continue;
    }

    final ProjectId addedId = pickOne(random, free);
    addFieldsTag(
      tester,
      scopeProjectsLabel,
      scene.catalog.nameOfProject(addedId),
    );
    check((tester: tester, scene: scene, projectId: addedId));
  }
}
