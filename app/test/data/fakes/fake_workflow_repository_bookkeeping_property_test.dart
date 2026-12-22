import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';

import '../../support/people_facing_refusal_matchers.dart';
import '../../support/random_inputs.dart';
import 'support/notification_counter.dart';
import 'support/refusals.dart';
import 'support/held_workflows.dart';
import 'support/workflow_inputs.dart';

bool _isArgumentRefusal(Object error) => error is PeopleFacingRefusal;

void main() {
  test('test_refuse_upload_problem_property_create_and_save_agree', () async {
    final Random random = seededRandom(68410);

    for (int i = 0; i < propertyIterations; i += 1) {
      final HeldWorkflow held = holdRandomUnsignedWorkflow(random, i);
      final Workflow candidate = random.nextBool()
          ? breakWorkflow(random, held.workflow)
          : addBlankStep(held.workflow);
      final bool shouldRefuse = describeUploadProblem(candidate) != null;

      final bool createRefused = await isRefused(
        () => held.repository.createWorkflow(candidate),
        isRefusal: _isArgumentRefusal,
      );
      final bool saveRefused = await isRefused(
        () => held.repository.saveWorkflow(candidate),
        isRefusal: _isArgumentRefusal,
      );

      expect(createRefused, shouldRefuse);
      expect(saveRefused, shouldRefuse);
    }
  });

  test('test_refuse_upload_problem_property_names_alone_refused', () async {
    final Random random = seededRandom(68411);

    for (int i = 0; i < propertyIterations; i += 1) {
      final HeldWorkflow held = holdRandomUnsignedWorkflow(random, i);
      final Workflow renamed = held.workflow.withName(
        pickOne(random, brokenWorkflowNames),
      );

      await expectLater(
        held.repository.saveWorkflow(renamed),
        throwsPeopleFacingRefusal,
      );
      await expectLater(
        held.repository.createWorkflow(renamed),
        throwsPeopleFacingRefusal,
      );
    }
  });

  test('test_refuse_upload_problem_property_sign_ignores_name', () async {
    final Random random = seededRandom(68412);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow renamed = randomValidWorkflow(
        random,
        index: i,
        signature: null,
      ).withName(pickOne(random, brokenWorkflowNames));
      final FakeWorkflowRepository repository = buildWorkflowRepository(
        workflows: <Workflow>[renamed],
        changes: const <WorkflowChange>[],
      );

      final Workflow signed = await repository.signWorkflow(renamed.id);

      expect(signed.signature, isNotNull);
    }
  });

  test('test_store_edit_property_returns_the_listed_version', () async {
    final Random random = seededRandom(68413);

    for (int i = 0; i < propertyIterations; i += 1) {
      final HeldWorkflow held = holdRandomSignedWorkflow(random, i);

      final Workflow stored = await held.repository.changeWorkflow(
        held.workflow.id,
        'Add tests',
        AgentKind.codex,
      );

      expect(held.repository.listWorkflows().single, same(stored));
    }
  });

  test('test_store_edit_property_refusals_store_nothing', () async {
    final Random random = seededRandom(68414);

    for (int i = 0; i < propertyIterations; i += 1) {
      final HeldWorkflow held = holdRandomSignedWorkflow(random, i);
      final NotificationCounter notifications = NotificationCounter();
      held.repository.addListener(notifications.record);

      await expectLater(
        held.repository.saveWorkflow(breakWorkflow(random, held.workflow)),
        throwsPeopleFacingRefusal,
      );

      expect(held.repository.listWorkflows().single, same(held.workflow));
      expect(held.repository.findPendingChange(held.workflow.id), isNull);
      expect(notifications.count, 0);
    }
  });

  test('test_store_edit_property_every_edit_path_keeps_signature', () async {
    final Random random = seededRandom(68415);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow seed = addBlankStep(randomSignedWorkflow(random, i));
      final FakeWorkflowRepository repository =
          buildUnchangedWorkflowRepository(<Workflow>[seed]);

      await repository.saveWorkflow(addBlankStep(seed));
      await repository.changeWorkflow(seed.id, 'More', AgentKind.geminiCli);
      await repository.fillAgentSettings(seed.id, seed.agents.last.id);

      expect(repository.findWorkflow(seed.id).signature, same(seed.signature));
    }
  });

  test('test_record_unsigned_edit_property_one_change_kept', () async {
    final Random random = seededRandom(68416);

    for (int i = 0; i < propertyIterations; i += 1) {
      final HeldWorkflow held = holdRandomSignedWorkflow(random, i);
      await held.repository.saveWorkflow(addBlankStep(held.workflow));
      final WorkflowChange? first = held.repository.findPendingChange(
        held.workflow.id,
      );
      final int editCount = 1 + random.nextInt(3);

      for (int edit = 0; edit < editCount; edit += 1) {
        final Workflow current = held.repository.findWorkflow(
          held.workflow.id,
        );
        await held.repository.saveWorkflow(addBlankStep(current));
      }

      expect(first, isNotNull);
      expect(held.repository.findPendingChange(held.workflow.id), same(first));
    }
  });

  test('test_record_unsigned_edit_property_says_who_and_when', () async {
    final Random random = seededRandom(68417);

    for (int i = 0; i < propertyIterations; i += 1) {
      final HeldWorkflow held = holdRandomSignedWorkflow(random, i);

      await held.repository.saveWorkflow(addBlankStep(held.workflow));

      final WorkflowChange? change = held.repository.findPendingChange(
        held.workflow.id,
      );
      expect(change?.changedBy, GalleryDeviceIds.airLaptop);
      expect(change?.changedAt, galleryNow);
      expect(change?.signedDocument, held.workflow.signature?.signedDocument);
    }
  });

  test('test_record_unsigned_edit_property_unsigned_never_changed', () async {
    final Random random = seededRandom(68418);

    for (int i = 0; i < propertyIterations; i += 1) {
      final HeldWorkflow held = holdRandomUnsignedWorkflow(random, i);

      await held.repository.saveWorkflow(addBlankStep(held.workflow));
      await held.repository.changeWorkflow(
        held.workflow.id,
        'More',
        AgentKind.claudeCode,
      );

      expect(held.repository.findPendingChange(held.workflow.id), isNull);
    }
  });
}
