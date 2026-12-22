import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/workflow_edits.dart';

import '../../support/random_inputs.dart';
import 'support/notification_counter.dart';
import 'support/picked_stored_workflows.dart';
import 'support/workflow_inputs.dart';

void main() {
  test('test_store_workflow_property_replaces_in_place', () async {
    final Random random = seededRandom(67209);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowPick? picked = pickRandomStoredWorkflow(random);
      if (picked == null) {
        continue;
      }
      final List<Workflow> before = picked.repository.listWorkflows();
      final Workflow stored = picked.stored;

      final Workflow saved = await picked.repository.saveWorkflow(
        addBlankStep(stored),
      );

      final List<Workflow> after = picked.repository.listWorkflows();
      expect(after, hasLength(before.length));
      for (int index = 0; index < before.length; index += 1) {
        final Workflow expected = before[index].id == stored.id
            ? saved
            : before[index];
        expect(after[index], same(expected));
      }
    }
  });

  test('test_store_workflow_property_saved_steps_are_found', () async {
    final Random random = seededRandom(67210);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StoredWorkflowPick? picked = pickRandomStoredWorkflow(random);
      if (picked == null) {
        continue;
      }
      final FakeWorkflowRepository repository = picked.repository;
      Workflow expected = picked.stored;
      final int editCount = 1 + random.nextInt(4);

      for (int edit = 0; edit < editCount; edit += 1) {
        expected = await repository.saveWorkflow(addBlankStep(expected));
      }

      final Workflow found = repository.findWorkflow(expected.id);
      expect(hasSameDesign(found, expected), isTrue);
      expect(found.agents, hasLength(expected.agents.length));
    }
  });

  test('test_store_workflow_property_notifies_once_per_save', () async {
    final Random random = seededRandom(67211);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SeededWorkflows? seeded = seedRandomWorkflows(random);
      if (seeded == null) {
        continue;
      }
      final FakeWorkflowRepository repository = seeded.repository;
      final NotificationCounter notifications = NotificationCounter();
      repository.addListener(notifications.record);
      final int saveCount = 1 + random.nextInt(5);

      for (int save = 0; save < saveCount; save += 1) {
        final Workflow stored = pickOne(random, repository.listWorkflows());
        await repository.saveWorkflow(addBlankStep(stored));
      }

      expect(notifications.count, saveCount);
    }
  });
}
