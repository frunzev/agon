import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/held_workflows.dart';
import 'support/workflow_inputs.dart';

void main() {
  test('test_claim_created_workflow_id_property_never_reused', () async {
    final Random random = seededRandom(68419);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeWorkflowRepository repository =
          buildUnchangedWorkflowRepository(const <Workflow>[]);
      final Set<WorkflowId> seenIds = <WorkflowId>{};
      final int createCount = 1 + random.nextInt(5);

      for (int create = 0; create < createCount; create += 1) {
        final Workflow created = await repository.createWorkflow(
          randomValidWorkflow(random, index: create, signature: null),
        );
        expect(seenIds.add(created.id), isTrue);
        if (random.nextBool()) {
          await repository.deleteWorkflow(created.id);
        }
      }
    }
  });

  test('test_claim_created_workflow_id_property_skips_seeded_ids', () async {
    final Random random = seededRandom(68420);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow seed = randomValidWorkflow(
        random,
        index: i,
        signature: null,
      );
      final Workflow taken = Workflow(
        id: const WorkflowId('created-workflow-1'),
        name: seed.name,
        availability: seed.availability,
        agents: seed.agents,
        connections: seed.connections,
        signature: null,
      );
      final FakeWorkflowRepository repository =
          buildUnchangedWorkflowRepository(<Workflow>[taken]);

      final Workflow created = await repository.createWorkflow(seed);

      expect(created.id, isNot(taken.id));
      expect(repository.findWorkflow(taken.id), same(taken));
    }
  });

  test('test_claim_created_workflow_id_property_ignores_given_id', () async {
    final Random random = seededRandom(68421);

    for (int i = 0; i < propertyIterations; i += 1) {
      final HeldWorkflow held = holdRandomUnsignedWorkflow(random, i);

      final Workflow created = await held.repository.createWorkflow(
        held.workflow,
      );

      expect(created.id, isNot(held.workflow.id));
      expect(held.repository.listWorkflows(), hasLength(2));
    }
  });

  test('test_is_listed_property_deleted_ids_free_but_unused', () async {
    final Random random = seededRandom(68425);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeWorkflowRepository repository =
          buildUnchangedWorkflowRepository(const <Workflow>[]);
      final Workflow first = await repository.createWorkflow(
        randomValidWorkflow(random, index: i, signature: null),
      );
      await repository.deleteWorkflow(first.id);

      final Workflow second = await repository.createWorkflow(
        randomValidWorkflow(random, index: i, signature: null),
      );

      expect(second.id, isNot(first.id));
    }
  });

  test('test_is_listed_property_created_ids_were_free', () async {
    final Random random = seededRandom(68426);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Workflow> seeded = randomSeededWorkflows(random);
      final FakeWorkflowRepository repository =
          buildUnchangedWorkflowRepository(seeded);
      final Set<WorkflowId> before = <WorkflowId>{
        for (final Workflow workflow in seeded) workflow.id,
      };

      final Workflow created = await repository.createWorkflow(
        randomValidWorkflow(random, index: i, signature: null),
      );

      expect(before, isNot(contains(created.id)));
    }
  });
}
