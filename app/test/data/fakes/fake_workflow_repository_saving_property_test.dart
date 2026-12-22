import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/data/rules/workflow_edits.dart';
import 'package:agent_orchestration/data/rules/workflow_graph.dart';

import '../../support/people_facing_refusal_matchers.dart';
import '../../support/random_inputs.dart';
import '../../support/rearranged_workflows.dart';
import 'support/notification_counter.dart';
import 'support/picked_stored_workflows.dart';
import 'support/workflow_inputs.dart';

List<WorkflowId> _listIds(FakeWorkflowRepository repository) {
  return <WorkflowId>[
    for (final Workflow workflow in repository.listWorkflows()) workflow.id,
  ];
}

List<WorkflowAgentId> _listStepOrder(Workflow workflow) {
  return <WorkflowAgentId>[
    for (final WorkflowAgent agent in orderAgents(workflow)) agent.id,
  ];
}

void main() {
  test(
    'test_create_workflow_property_refuses_what_the_node_refuses',
    () async {
      final Random random = seededRandom(67201);

      for (int i = 0; i < propertyIterations; i += 1) {
        final FakeWorkflowRepository repository = buildWorkflowRepository(
          workflows: randomSeededWorkflows(random),
          changes: const <WorkflowChange>[],
        );
        final NotificationCounter notifications = NotificationCounter();
        repository.addListener(notifications.record);
        final List<WorkflowId> idsBefore = _listIds(repository);
        final Workflow broken = breakWorkflow(
          random,
          randomValidWorkflow(random, index: i, signature: null),
        );
        expect(describeUploadProblem(broken), isNotNull);

        await expectLater(
          repository.createWorkflow(broken),
          throwsPeopleFacingRefusal,
        );

        expect(_listIds(repository), orderedEquals(idsBefore));
        expect(notifications.count, 0);
      }
    },
  );

  test('test_create_workflow_property_new_unsigned_record', () async {
    final Random random = seededRandom(67202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeWorkflowRepository repository = buildWorkflowRepository(
        workflows: randomSeededWorkflows(random),
        changes: const <WorkflowChange>[],
      );
      final List<WorkflowId> idsBefore = _listIds(repository);
      final Workflow unsaved = randomValidWorkflow(
        random,
        index: random.nextInt(4),
        signature: random.nextBool() ? buildSampleSignature() : null,
      );

      final Workflow created = await repository.createWorkflow(unsaved);

      expect(idsBefore, isNot(contains(created.id)));
      expect(created.signature, isNull);
      expect(hasSameDesign(created, unsaved), isTrue);
      expect(repository.findWorkflow(created.id), same(created));
      expect(repository.findPendingChange(created.id), isNull);
    }
  });

  test('test_create_workflow_property_valid_ones_notify_once', () async {
    final Random random = seededRandom(67203);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeWorkflowRepository repository = buildWorkflowRepository(
        workflows: const <Workflow>[],
        changes: const <WorkflowChange>[],
      );
      final NotificationCounter notifications = NotificationCounter();
      repository.addListener(notifications.record);
      final Workflow unsaved = randomValidWorkflow(
        random,
        index: i,
        signature: null,
      );
      expect(describeUploadProblem(unsaved), isNull);

      await repository.createWorkflow(unsaved);

      expect(notifications.count, 1);
      expect(repository.listWorkflows(), hasLength(1));
    }
  });

  test('test_save_workflow_property_unknown_ids_are_not_found', () async {
    final Random random = seededRandom(67204);

    for (int i = 0; i < propertyIterations; i += 1) {
      final FakeWorkflowRepository repository = buildSeededWorkflowRepository(
        random,
        randomSeededWorkflows(random),
      );
      final List<WorkflowId> idsBefore = _listIds(repository);
      final Workflow unknown = randomValidWorkflow(
        random,
        index: 1000 + i,
        signature: null,
      );

      await expectLater(
        repository.saveWorkflow(unknown),
        throwsA(isA<RecordNotFound>()),
      );
      expect(_listIds(repository), orderedEquals(idsBefore));
    }
  });

  test('test_save_workflow_property_refuses_broken_workflows', () async {
    final Random random = seededRandom(67205);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowPick? picked = pickRandomStoredWorkflow(random);
      if (picked == null) {
        continue;
      }
      final Workflow stored = picked.stored;
      final Workflow broken = breakWorkflow(random, stored);

      await expectLater(
        picked.repository.saveWorkflow(broken),
        throwsPeopleFacingRefusal,
      );
      expect(picked.repository.findWorkflow(stored.id), same(stored));
    }
  });

  test('test_save_workflow_property_keeps_the_stored_signature', () async {
    final Random random = seededRandom(67206);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowPick? picked = pickRandomStoredWorkflow(random);
      if (picked == null) {
        continue;
      }
      final Workflow stored = picked.stored;
      final Workflow edited = addBlankStep(stored);
      final Workflow forged = Workflow(
        id: edited.id,
        name: edited.name,
        availability: edited.availability,
        agents: edited.agents,
        connections: edited.connections,
        signature: stored.signature == null ? buildSampleSignature() : null,
      );

      final Workflow saved = await picked.repository.saveWorkflow(forged);

      expect(saved.signature, same(stored.signature));
      final Workflow found = picked.repository.findWorkflow(stored.id);
      expect(found.signature, same(stored.signature));
    }
  });

  test('test_save_workflow_property_edits_unseal_signed_ones', () async {
    final Random random = seededRandom(67207);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowState? picked = pickRandomStoredWorkflowState(
        random,
      );
      if (picked == null) {
        continue;
      }

      await picked.repository.saveWorkflow(addBlankStep(picked.stored));

      final WorkflowId storedId = picked.stored.id;
      final SignatureState before = picked.signatureState;
      final SignatureState after = readSignatureState(
        picked.repository,
        storedId,
      );
      final SignatureState expected = before == SignatureState.notSignedYet
          ? SignatureState.notSignedYet
          : SignatureState.changedNotSigned;
      expect(after, expected);
      final WorkflowChange? change = picked.repository.findPendingChange(
        storedId,
      );
      if (before == SignatureState.signed) {
        expect(
          change?.signedDocument,
          picked.stored.signature?.signedDocument,
        );
      }
    }
  });

  test('test_save_workflow_property_unchanged_steps_stay_signed', () async {
    final Random random = seededRandom(67208);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowState? picked = pickRandomStoredWorkflowState(
        random,
      );
      if (picked == null) {
        continue;
      }
      final FakeWorkflowRepository repository = picked.repository;
      final Workflow stored = picked.stored;
      final SignatureState before = picked.signatureState;
      final WorkflowChange? changeBefore = repository.findPendingChange(
        stored.id,
      );
      final Workflow resaved = random.nextBool()
          ? stored
          : moveEveryWorkflowStep(random, stored);
      final bool keepsStepOrder = listEquals(
        _listStepOrder(stored),
        _listStepOrder(resaved),
      );
      final bool unseals = before == SignatureState.signed && !keepsStepOrder;

      await repository.saveWorkflow(resaved);

      final SignatureState after = readSignatureState(repository, stored.id);
      expect(after, unseals ? SignatureState.changedNotSigned : before);
      if (keepsStepOrder) {
        expect(repository.findPendingChange(stored.id), same(changeBefore));
      }
    }
  });
}
