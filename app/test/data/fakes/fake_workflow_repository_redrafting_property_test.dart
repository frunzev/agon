import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../support/people_facing_refusal_matchers.dart';
import '../../support/random_inputs.dart';
import 'support/picked_stored_workflows.dart';
import 'support/workflow_inputs.dart';

const List<String> _blankRequests = <String>['', ' ', '\t\n', '  '];

typedef _ChosenAgent = ({
  FakeWorkflowRepository repository,
  Workflow workflow,
  WorkflowAgent chosen,
});

Future<_ChosenAgent?> _pickAgentAfterAddingBlankStep(Random random) async {
  final StoredWorkflowPick? picked = pickRandomStoredWorkflow(random);
  if (picked == null) {
    return null;
  }
  final Workflow workflow = await picked.repository.saveWorkflow(
    addBlankStep(picked.stored),
  );
  final WorkflowAgent chosen = pickOne(random, workflow.agents);
  return (repository: picked.repository, workflow: workflow, chosen: chosen);
}

SignatureState _expectedStateAfterEdit(SignatureState before) {
  if (before == SignatureState.notSignedYet) {
    return SignatureState.notSignedYet;
  }
  return SignatureState.changedNotSigned;
}

void main() {
  test('test_change_workflow_property_blank_requests_refused', () async {
    final Random random = seededRandom(67501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowPick? picked = pickRandomStoredWorkflow(random);
      if (picked == null) {
        continue;
      }
      final Workflow workflow = picked.stored;

      await expectLater(
        picked.repository.changeWorkflow(
          workflow.id,
          pickOne(random, _blankRequests),
          pickOne(random, AgentKind.values),
        ),
        throwsPeopleFacingRefusal,
      );
      await expectLater(
        picked.repository.changeWorkflow(
          WorkflowId('missing-$i'),
          'Add a review step',
          pickOne(random, AgentKind.values),
        ),
        throwsA(isA<RecordNotFound>()),
      );
      expect(picked.repository.findWorkflow(workflow.id), same(workflow));
    }
  });

  test('test_change_workflow_property_adds_one_valid_step', () async {
    final Random random = seededRandom(67502);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowPick? picked = pickRandomStoredWorkflow(random);
      if (picked == null) {
        continue;
      }
      final Workflow workflow = picked.stored;
      final String request = '  Add ${randomText(random)}x ';

      final Workflow changed = await picked.repository.changeWorkflow(
        workflow.id,
        request,
        pickOne(random, AgentKind.values),
      );

      expect(changed.agents, hasLength(workflow.agents.length + 1));
      expect(changed.agents.take(workflow.agents.length), workflow.agents);
      expect(changed.agents.last.task, request.trim());
      expect(describeUploadProblem(changed), isNull);
      expect(picked.repository.findWorkflow(workflow.id), same(changed));
    }
  });

  test('test_change_workflow_property_unseals_signed_ones', () async {
    final Random random = seededRandom(67503);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowState? picked = pickRandomStoredWorkflowState(
        random,
      );
      if (picked == null) {
        continue;
      }
      final FakeWorkflowRepository repository = picked.repository;
      final Workflow workflow = picked.stored;

      final Workflow changed = await repository.changeWorkflow(
        workflow.id,
        'Add a review step',
        pickOne(random, AgentKind.values),
      );

      expect(changed.signature, same(workflow.signature));
      expect(
        readSignatureState(repository, workflow.id),
        _expectedStateAfterEdit(picked.signatureState),
      );
    }
  });

  test('test_fill_agent_settings_property_unknown_ids_refused', () async {
    final Random random = seededRandom(67504);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowPick? picked = pickRandomStoredWorkflow(random);
      if (picked == null) {
        continue;
      }
      final Workflow workflow = picked.stored;
      final FakeWorkflowRepository repository = picked.repository;
      final WorkflowAgentId unknownAgent = WorkflowAgentId(
        'missing ${randomText(random)}',
      );

      await expectLater(
        repository.fillAgentSettings(workflow.id, unknownAgent),
        throwsStateError,
      );
      await expectLater(
        repository.fillAgentSettings(WorkflowId('missing-$i'), unknownAgent),
        throwsA(isA<RecordNotFound>()),
      );
      expect(repository.findWorkflow(workflow.id), same(workflow));
    }
  });

  test('test_fill_agent_settings_property_only_that_step_is_set', () async {
    final Random random = seededRandom(67505);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _ChosenAgent? picked = await _pickAgentAfterAddingBlankStep(
        random,
      );
      if (picked == null) {
        continue;
      }

      final Workflow filled = await picked.repository.fillAgentSettings(
        picked.workflow.id,
        picked.chosen.id,
      );

      final WorkflowAgent chosen = picked.chosen;
      final WorkflowAgent result = filled.findAgent(chosen.id);
      expect(result.kind, isNotNull);
      expect(result.task.trim(), isNotEmpty);
      expect(result.name, chosen.name);
      expect(result.position, chosen.position);
      for (final WorkflowAgent other in picked.workflow.agents) {
        if (other.id != chosen.id) {
          expect(filled.findAgent(other.id), other);
        }
      }
      expect(filled.connections, picked.workflow.connections);
    }
  });

  test('test_fill_agent_settings_property_filling_twice_is_once', () async {
    final Random random = seededRandom(67506);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _ChosenAgent? picked = await _pickAgentAfterAddingBlankStep(
        random,
      );
      if (picked == null) {
        continue;
      }

      final FakeWorkflowRepository repository = picked.repository;
      final WorkflowId workflowId = picked.workflow.id;
      final Workflow once = await repository.fillAgentSettings(
        workflowId,
        picked.chosen.id,
      );
      final WorkflowChange? changeAfterOnce = repository.findPendingChange(
        workflowId,
      );
      final Workflow twice = await repository.fillAgentSettings(
        workflowId,
        picked.chosen.id,
      );

      expect(twice.agents, once.agents);
      expect(repository.findPendingChange(workflowId), same(changeAfterOnce));
    }
  });

  test('test_fill_agent_settings_property_unseals_when_it_fills', () async {
    final Random random = seededRandom(67507);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow seeded = randomValidWorkflow(
        random,
        index: i,
        signature: buildSampleSignature(),
      );
      final Workflow signed = addBlankStep(seeded);
      final FakeWorkflowRepository repository = buildWorkflowRepository(
        workflows: <Workflow>[signed],
        changes: const <WorkflowChange>[],
      );
      final WorkflowAgent chosen = pickOne(random, signed.agents);
      final bool needsFilling =
          chosen.kind == null || chosen.task.trim().isEmpty;

      await repository.fillAgentSettings(signed.id, chosen.id);

      final SignatureState expected = needsFilling
          ? SignatureState.changedNotSigned
          : SignatureState.signed;
      expect(readSignatureState(repository, signed.id), expected);
    }
  });
}
