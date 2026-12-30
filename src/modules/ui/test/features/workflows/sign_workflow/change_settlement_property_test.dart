import 'dart:math';

import 'package:agent_orchestration/features/workflows/sign_workflow/change_settlement.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../design_workflow/random_workflow_records.dart';

Matcher _isStillUnsignedRefusal() {
  return isA<PeopleFacingRefusal>().having(
    (PeopleFacingRefusal refusal) => refusal.message,
    'message',
    stillUnsignedExplanation,
  );
}

typedef _WaitingChange = ({
  Workflow workflow,
  FakeWorkflowRepository workflows,
});

_WaitingChange _randomWorkflowWithWaitingChange(Random random) {
  final Workflow workflow = randomSignableWorkflow(random);
  final FakeWorkflowRepository workflows = buildRecordRepository(
    workflows: <Workflow>[workflow],
    changes: <WorkflowChange>[randomChangeOf(random, workflow)],
  );
  return (workflow: workflow, workflows: workflows);
}

void main() {
  test('test_settle_to_signed_version_property_refuses_while_a_change_'
      'still_waits', () async {
    final Random random = seededRandom(1231001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _WaitingChange waiting = _randomWorkflowWithWaitingChange(random);
      final Workflow workflow = waiting.workflow;

      final Future<void> settling = settleToSignedVersion(
        workflowRepository: waiting.workflows,
        workflowId: workflow.id,
        settle: (WorkflowId _) async => workflow,
      );

      await expectLater(settling, throwsA(_isStillUnsignedRefusal()));
    }
  });

  test('test_settle_to_signed_version_property_refuses_a_settled_workflow_'
      'without_a_signature', () async {
    final Random random = seededRandom(1231002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow signed = randomSignableWorkflow(random);
      final Workflow unsigned = signed.withSignature(null);
      final FakeWorkflowRepository workflows = buildRecordRepository(
        workflows: <Workflow>[signed],
        changes: const <WorkflowChange>[],
      );

      final Future<void> settling = settleToSignedVersion(
        workflowRepository: workflows,
        workflowId: signed.id,
        settle: (WorkflowId _) async => unsigned,
      );

      await expectLater(settling, throwsA(_isStillUnsignedRefusal()));
    }
  });

  test('test_settle_to_signed_version_property_completes_once_signed_and_'
      'settles_exactly_once', () async {
    final Random random = seededRandom(1231003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow signed = randomSignableWorkflow(random);
      final FakeWorkflowRepository workflows = buildRecordRepository(
        workflows: <Workflow>[signed],
        changes: const <WorkflowChange>[],
      );
      final List<WorkflowId> settledIds = <WorkflowId>[];

      await settleToSignedVersion(
        workflowRepository: workflows,
        workflowId: signed.id,
        settle: (WorkflowId workflowId) async {
          settledIds.add(workflowId);
          return signed;
        },
      );

      expect(settledIds, <WorkflowId>[signed.id]);
    }
  });

  test('test_settle_to_signed_version_property_keeps_the_settlement_'
      'refusal', () async {
    final Random random = seededRandom(1231004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _WaitingChange waiting = _randomWorkflowWithWaitingChange(random);
      final Workflow workflow = waiting.workflow;
      final PeopleFacingRefusal refusal = PeopleFacingRefusal(
        'Refused ${randomText(random)}',
      );

      final Future<void> settling = settleToSignedVersion(
        workflowRepository: waiting.workflows,
        workflowId: workflow.id,
        settle: (WorkflowId _) async => throw refusal,
      );

      await expectLater(settling, throwsA(same(refusal)));
    }
  });
}
