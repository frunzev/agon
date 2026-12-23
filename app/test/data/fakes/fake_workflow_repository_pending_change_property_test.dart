import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/workflow_inputs.dart';

void main() {
  test('test_find_pending_change_property_returns_seeded_changes', () {
    final Random random = seededRandom(67110);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SeededWorkflows? seeded = seedRandomWorkflows(random);
      if (seeded == null) {
        continue;
      }

      for (final Workflow workflow in seeded.workflows) {
        final List<WorkflowChange> expected = <WorkflowChange>[
          for (final WorkflowChange change in seeded.changes)
            if (change.workflowId == workflow.id) change,
        ];
        final WorkflowChange? found = seeded.repository.findPendingChange(
          workflow.id,
        );
        expect(found, expected.isEmpty ? isNull : same(expected.single));
      }
    }
  });

  test('test_find_pending_change_property_unknown_ids_have_none', () {
    final Random random = seededRandom(67111);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Workflow> seeded = randomSeededWorkflows(random);
      final FakeWorkflowRepository repository = buildWorkflowRepository(
        workflows: seeded,
        changes: randomChangesFor(random, seeded),
      );
      final WorkflowId unknown = WorkflowId(randomText(random));

      expect(repository.findPendingChange(unknown), isNull);
    }
  });

  test('test_discard_change_property_never_signed_workflows_keep_their_'
      'change', () async {
    final Random random = seededRandom(67113);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow unsigned = randomValidWorkflow(
        random,
        index: i,
        signature: null,
      );
      final WorkflowChange change = buildSampleChange(unsigned.id);
      final FakeWorkflowRepository repository = buildWorkflowRepository(
        workflows: <Workflow>[unsigned],
        changes: <WorkflowChange>[change],
      );

      await expectLater(
        repository.discardChange(unsigned.id),
        throwsA(isA<PeopleFacingRefusal>()),
      );

      expect(repository.findPendingChange(unsigned.id), same(change));
    }
  });

  test('test_find_pending_change_property_signing_clears_it', () async {
    final Random random = seededRandom(67112);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SeededWorkflows? seeded = seedRandomWorkflows(random);
      if (seeded == null || seeded.changes.isEmpty) {
        continue;
      }
      final FakeWorkflowRepository repository = seeded.repository;
      final WorkflowId changedId = pickOne(random, seeded.changes).workflowId;

      if (random.nextBool()) {
        await repository.signWorkflow(changedId);
      } else {
        await repository.discardChange(changedId);
      }

      expect(repository.findPendingChange(changedId), isNull);
    }
  });
}
