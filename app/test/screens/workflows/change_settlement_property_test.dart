import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/fakes/workflow_signed_content.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/workflows/change_settlement.dart';

import '../../support/random_inputs.dart';
import 'random_workflow_records.dart';

Matcher _isStillUnsignedRefusal() {
  return isA<PeopleFacingRefusal>().having(
    (PeopleFacingRefusal refusal) => refusal.message,
    'message',
    stillUnsignedExplanation,
  );
}

void main() {
  test('test_settle_to_signed_version_property_refuses_while_a_change_'
      'still_waits', () async {
    final Random random = seededRandom(1231001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomSignableWorkflow(random);
      final FakeWorkflowRepository workflows = buildRecordRepository(
        workflows: <Workflow>[workflow],
        changes: <WorkflowChange>[randomChangeOf(random, workflow)],
      );

      final Future<void> settling = settleToSignedVersion(
        workflowRepository: workflows,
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
      final Workflow unsigned = replaceSignature(signed, null);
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
      final Workflow workflow = randomSignableWorkflow(random);
      final FakeWorkflowRepository workflows = buildRecordRepository(
        workflows: <Workflow>[workflow],
        changes: <WorkflowChange>[randomChangeOf(random, workflow)],
      );
      final PeopleFacingRefusal refusal = PeopleFacingRefusal(
        'Refused ${randomText(random)}',
      );

      final Future<void> settling = settleToSignedVersion(
        workflowRepository: workflows,
        workflowId: workflow.id,
        settle: (WorkflowId _) async => throw refusal,
      );

      await expectLater(settling, throwsA(same(refusal)));
    }
  });
}
