import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflows.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';

import '../../support/item_menus.dart';
import '../../support/random_inputs.dart';
import '../support/random_page_windows.dart';
import '../support/row_menu_checks.dart';
import 'workflows_screen_scene.dart';

const String _openLabel = 'Open';
const String _editDiagramLabel = 'Edit diagram';
const String _confirmDeleteLabel = 'Delete workflow';

List<String> _expectedLabels(SignatureState state) {
  if (state == SignatureState.notSignedYet) {
    return const <String>[_editDiagramLabel, deleteMenuLabel];
  }
  return const <String>[_openLabel, _editDiagramLabel, deleteMenuLabel];
}

Future<WorkflowsScene> _openWorkflows(
  WidgetTester tester,
  Random random,
) async {
  final WorkflowsScene scene = buildWorkflowsScene(
    random,
    randomSceneWorkflows(random),
  );
  await pumpPageInRandomWindow(tester, random: random, page: scene.screen);
  return scene;
}

List<WorkflowId> _listWorkflowIds(WorkflowsScene scene) {
  return <WorkflowId>[
    for (final Workflow workflow in scene.workflows.listWorkflows())
      workflow.id,
  ];
}

Finder _findWorkflowTitle(Workflow workflow) {
  return find.descendant(
    of: find.byType(WorkflowsScreen),
    matching: find.text(workflow.name),
  );
}

typedef _PickedWorkflow = ({WorkflowsScene scene, Workflow workflow});

typedef _PickedWorkflowCheck = Future<void> Function(
  WidgetTester tester,
  Random random,
  _PickedWorkflow picked,
);

Future<void> _checkEachPickedWorkflow(
  WidgetTester tester,
  Random random,
  _PickedWorkflowCheck check,
) async {
  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final WorkflowsScene scene = await _openWorkflows(tester, random);
    final List<Workflow> listed = scene.workflows.listWorkflows();
    if (listed.isEmpty) {
      continue;
    }
    final Workflow workflow = pickOne(random, listed);

    await check(tester, random, (scene: scene, workflow: workflow));
  }
}

Future<void> _expectOpenAndEditReachTheWorkflow(
  WidgetTester tester,
  Random random,
  _PickedWorkflow picked,
) async {
  final Workflow workflow = picked.workflow;
  final SignatureState state = findExpectedState(picked.scene, workflow);
  final List<String> labels = _expectedLabels(state);
  final String chosen = pickOne(random, <String>[
    for (final String label in labels)
      if (label != deleteMenuLabel) label,
  ]);

  await rightClick(tester, _findWorkflowTitle(workflow));
  expect(readMenuLabels(), labels);
  await chooseMenuEntry(tester, chosen);

  final AppRoute expected = chosen == _openLabel
      ? findWorkflowRoute(workflow.id, state)
      : WorkflowBuilderRoute(workflow.id, opening: BuilderOpening.forEditing);
  expect(picked.scene.navigation.routes, <AppRoute>[
    workflowsSectionRoute,
    expected,
  ]);
}

Future<void> _expectDeletionConfirmedFirst(
  WidgetTester tester,
  Random random,
  _PickedWorkflow picked,
) async {
  final Workflow workflow = picked.workflow;

  await expectMenuDeletionConfirmedFirst<WorkflowId>(
    tester,
    rowTarget: _findWorkflowTitle(workflow),
    confirmationTitle: 'Delete ${workflow.name}?',
    confirmLabel: _confirmDeleteLabel,
    listIds: () => _listWorkflowIds(picked.scene),
    deletedId: workflow.id,
    navigation: picked.scene.navigation,
  );
}

void main() {
  testWidgets('test_workflows_screen_list_workflow_actions_property_offers_'
      'what_the_signature_allows', (WidgetTester tester) async {
    final Random random = seededRandom(97401);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowsScene scene = await _openWorkflows(tester, random);

      for (final Workflow workflow in scene.workflows.listWorkflows()) {
        final ListRowData row = findListedRow(
          tester,
          screen: find.byType(WorkflowsScreen),
          key: ValueKey<WorkflowId>(workflow.id),
        );
        final SignatureState state = findExpectedState(scene, workflow);
        expect(readActionLabels(row), _expectedLabels(state));
      }
    }
  });

  testWidgets('test_workflows_screen_list_workflow_actions_property_open_and_'
      'edit_reach_the_clicked_workflow', (WidgetTester tester) async {
    await _checkEachPickedWorkflow(
      tester,
      seededRandom(97402),
      _expectOpenAndEditReachTheWorkflow,
    );
  });

  testWidgets('test_workflows_screen_list_workflow_actions_property_delete_'
      'confirms_before_removing_only_that_workflow', (
    WidgetTester tester,
  ) async {
    await _checkEachPickedWorkflow(
      tester,
      seededRandom(97403),
      _expectDeletionConfirmedFirst,
    );
  });
}
