import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/workflow_records.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/changed_workflows.dart';
import '../../../support/random_inputs.dart';
import '../fakes/support/missing_record_matchers.dart';
import '../fakes/support/workflow_inputs.dart';

const int _largestChangeCount = 6;

List<WorkflowChange> _randomChanges(Random random) {
  final int count = random.nextInt(_largestChangeCount);
  return <WorkflowChange>[
    for (int index = 0; index < count; index += 1)
      buildSampleChange(WorkflowId('workflow-${random.nextInt(4)}')),
  ];
}

void main() {
  test('test_find_workflow_in_property_finds_every_listed_workflow', () {
    final Random random = seededRandom(78401);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Workflow> workflows = randomSeededWorkflows(random);
      for (final Workflow workflow in workflows) {
        expect(findWorkflowIn(workflows, workflow.id), same(workflow));
      }
    }
  });

  test('test_find_workflow_in_property_missing_names_the_workflow', () {
    final Random random = seededRandom(78402);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String missing = 'missing-${randomText(random)}';
      expect(
        () =>
            findWorkflowIn(randomSeededWorkflows(random), WorkflowId(missing)),
        throwsMissingRecord(workflowKind, missing),
      );
    }
  });

  test('test_find_workflow_in_property_first_match_wins', () {
    final Random random = seededRandom(78403);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow first = randomValidWorkflow(
        random,
        index: 0,
        signature: null,
      );
      final Workflow second = first.withName('second');

      expect(findWorkflowIn(<Workflow>[first, second], first.id), same(first));
    }
  });

  test('test_refuse_missing_change_property_missing_change_is_not_found', () {
    final Random random = seededRandom(78407);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String identifier = randomText(random);
      expect(
        () => refuseMissingChange(null, WorkflowId(identifier)),
        throwsMissingRecord(workflowChangeKind, identifier),
      );
    }
  });

  test('test_refuse_missing_change_property_present_change_passes', () {
    final Random random = seededRandom(78408);
    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowId workflowId = WorkflowId(randomText(random));
      refuseMissingChange(buildSampleChange(workflowId), workflowId);
    }
  });

  test('test_refuse_missing_change_property_any_change_passes_for_any_'
      'id', () {
    final Random random = seededRandom(78409);
    for (int i = 0; i < propertyIterations; i += 1) {
      refuseMissingChange(
        buildSampleChange(WorkflowId(randomText(random))),
        WorkflowId(randomText(random)),
      );
    }
  });

  test('test_find_change_of_property_finds_the_first_change_of_the_'
      'workflow', () {
    final Random random = seededRandom(92707);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkflowChange> changes = _randomChanges(random);
      final WorkflowId wanted = WorkflowId('workflow-${random.nextInt(4)}');

      final WorkflowChange? found = findChangeOf(changes, wanted);

      final List<WorkflowChange> matching = <WorkflowChange>[
        for (final WorkflowChange change in changes)
          if (change.workflowId == wanted) change,
      ];
      if (matching.isEmpty) {
        expect(found, isNull);
      } else {
        expect(found, same(matching.first));
      }
    }
  });

  test('test_find_change_of_property_finds_nothing_in_an_empty_list', () {
    final Random random = seededRandom(92708);

    for (int i = 0; i < propertyIterations; i += 1) {
      expect(
        findChangeOf(const <WorkflowChange>[], WorkflowId(randomText(random))),
        isNull,
      );
    }
  });

  test('test_find_change_of_property_ignores_changes_of_other_'
      'workflows', () {
    final Random random = seededRandom(92709);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkflowChange> changes = _randomChanges(random);
      final WorkflowId absent = WorkflowId('absent-${randomText(random)}');

      expect(findChangeOf(changes, absent), isNull);
    }
  });
}
