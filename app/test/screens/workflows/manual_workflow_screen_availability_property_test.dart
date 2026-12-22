import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/rules/scope_rules.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:agent_orchestration/screens/workflows.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_link.dart';

import '../../support/form_finders.dart';
import '../../support/random_inputs.dart';
import 'manual_workflow_scene.dart';
import 'support/availability_scenes.dart';

const WorkspaceId _storedWorkspaceId = GalleryWorkspaceIds.acme;

Future<Workflow> _saveRandomWorkflow(
  WidgetTester tester,
  ManualScene scene, {
  required String name,
  required Random random,
}) async {
  await tester.enterText(findFieldInput(workflowNameLabel), name);
  await addRandomSteps(tester, random);
  await fillEveryStep(tester);

  await tapManualLabel(tester, signAndSaveLabel);
  await tester.pump();

  return scene.stored.listWorkflows().last;
}

List<Workspace> _pickLimitingWorkspaces(
  Random random,
  List<Workspace> workspaces,
) {
  final List<Workspace> chosen = <Workspace>[];
  for (final Workspace workspace in workspaces) {
    final bool isStoredWorkspace = workspace.id == _storedWorkspaceId;
    if (isStoredWorkspace || random.nextBool()) {
      chosen.add(workspace);
    }
  }
  chosen.shuffle(random);
  return chosen;
}

void main() {
  testWidgets('test_manual_workflow_screen_property_saves_for_every_'
      'workspace_unless_limited', (WidgetTester tester) async {
    final Random random = seededRandom(1220902);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ManualScene scene = await openManualScene(
        tester,
        random,
        refusal: null,
      );

      final Workflow saved = await _saveRandomWorkflow(
        tester,
        scene,
        name: 'made-$i',
        random: random,
      );

      expect(saved.name, 'made-$i');
      expect(saved.availability, isA<AllWorkspaces>());
      final List<Workspace> workspaces = scene.dependencies.workspaceRepository
          .listWorkspaces();
      expect(workspaces.length, greaterThan(1));
      for (final Workspace workspace in workspaces) {
        expect(
          includesWorkspace(saved.availability, workspace.id),
          isTrue,
          reason: workspace.name,
        );
      }
    }
  });

  testWidgets('test_manual_workflow_screen_property_saves_only_for_the_'
      'workspaces_it_is_limited_to', (WidgetTester tester) async {
    final Random random = seededRandom(1220904);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ManualScene scene = await openManualScene(
        tester,
        random,
        refusal: null,
      );
      final List<Workspace> workspaces = scene.dependencies.workspaceRepository
          .listWorkspaces();
      final List<Workspace> chosen = _pickLimitingWorkspaces(
        random,
        workspaces,
      );
      final String everyWorkspaceLink =
          '$availableInPrefix'
          '${describeAvailability(const AllWorkspaces(), workspaces)}';
      await tapManualLabel(tester, everyWorkspaceLink);
      await tester.pumpAndSettle();
      await chooseWorkspacesInDialog(tester, chosen);

      final List<WorkspaceId> chosenIds = <WorkspaceId>[
        for (final Workspace workspace in chosen) workspace.id,
      ];
      final String limitedLink =
          '$availableInPrefix'
          '${describeAvailability(OnlyWorkspaces(chosenIds), workspaces)}';
      expect(find.text(limitedLink), findsOneWidget);

      final Workflow saved = await _saveRandomWorkflow(
        tester,
        scene,
        name: 'limited-$i',
        random: random,
      );

      expect(saved.availability, isA<OnlyWorkspaces>());
      expect((saved.availability as OnlyWorkspaces).workspaces, chosenIds);
      for (final Workspace workspace in workspaces) {
        expect(
          includesWorkspace(saved.availability, workspace.id),
          chosenIds.contains(workspace.id),
          reason: workspace.name,
        );
      }
    }
  });
}
