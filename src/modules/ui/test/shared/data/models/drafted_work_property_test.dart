import 'dart:math';

import 'package:agent_orchestration/shared/data/models/drafted_work.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/sample_records.dart';

DraftedWork _draftWorkFrom(
  Random random,
  TaskDraft taskDraft, {
  required ProjectId? projectId,
}) {
  return DraftedWork(
    title: taskDraft.title,
    details: taskDraft.details,
    projectId: projectId,
    doer: taskDraft.doer,
    runsOn: taskDraft.runsOn,
    agentPlace: taskDraft.agentPlace,
    skills: taskDraft.skills,
    usesAutomaticSkills: taskDraft.usesAutomaticSkills,
    approvalPolicy: taskDraft.approvalPolicy,
    schedule: random.nextBool() ? randomJobSchedule(random) : null,
  );
}

void main() {
  test('test_to_task_draft_property_keeps_every_field', () {
    final Random random = seededRandom(67201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TaskDraft expected = randomTaskDraft(random);

      final TaskDraft converted = _draftWorkFrom(
        random,
        expected,
        projectId: expected.projectId,
      ).toTaskDraft();

      expect(converted.title, expected.title);
      expect(converted.details, expected.details);
      expect(converted.projectId, expected.projectId);
      expect(converted.doer, expected.doer);
      expect(converted.runsOn, expected.runsOn);
      expect(converted.agentPlace, expected.agentPlace);
      expect(converted.skills, expected.skills);
      expect(converted.usesAutomaticSkills, expected.usesAutomaticSkills);
      expect(converted.approvalPolicy, expected.approvalPolicy);
    }
  });

  test('test_to_task_draft_property_refuses_work_without_a_project', () {
    final Random random = seededRandom(67202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TaskDraft taskDraft = randomTaskDraft(random);
      final DraftedWork homeless = _draftWorkFrom(
        random,
        taskDraft,
        projectId: null,
      );

      expect(
        homeless.toTaskDraft,
        throwsA(
          isA<PeopleFacingRefusal>().having(
            (PeopleFacingRefusal refusal) => refusal.message,
            'message',
            contains(taskDraft.title),
          ),
        ),
      );
    }
  });
}
