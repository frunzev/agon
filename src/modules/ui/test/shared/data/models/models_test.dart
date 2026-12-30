import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_runs.dart';
import '../../../support/gallery/gallery_workflows.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_step_status_change.dart';
import '../../../support/sample_records.dart';
import '../../../support/workflow_agent_lookup.dart';

void main() {
  test('test_to_draft_property_round_trips_through_from_draft', () {
    final Random random = seededRandom(1101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TaskDraft draft = randomTaskDraft(random);
      final Task task = Task.fromDraft(
        id: const TaskId('task'),
        draft: draft,
        schedule: null,
        status: pickOne(random, TaskStatus.values),
        createdAt: galleryNow,
      );
      final TaskDraft roundTripped = task.toDraft();

      expect(roundTripped.title, draft.title);
      expect(roundTripped.details, draft.details);
      expect(roundTripped.projectId, draft.projectId);
      expect(roundTripped.doer, draft.doer);
      expect(roundTripped.runsOn, draft.runsOn);
      expect(roundTripped.skills, draft.skills);
      expect(roundTripped.approvalPolicy, draft.approvalPolicy);
      expect(() => task.skills.add(sampleSkillIds.first), throwsA(anything));
    }
  });

  test('test_equality_property_doers_and_targets_compare_by_value', () {
    final Random random = seededRandom(1103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TaskDoer doer = randomTaskDoer(random);
      final TaskDoer other = randomTaskDoer(random);
      final RunnerTarget target = randomRunnerTarget(random);
      final RunnerTarget otherTarget = randomRunnerTarget(random);

      expect(doer == other, doer.hashCode == other.hashCode);
      expect(target == otherTarget, target.hashCode == otherTarget.hashCode);
      expect(doer == doer, isTrue);
    }
  });

  test('test_from_iso_number_property_round_trips_weekdays', () {
    final Random random = seededRandom(1104);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Weekday weekday = pickOne(random, Weekday.values);
      expect(Weekday.fromIsoNumber(weekday.isoNumber), weekday);
      final int outside = random.nextBool() ? -random.nextInt(9) : 8;
      expect(() => Weekday.fromIsoNumber(outside), throwsRangeError);
    }
  });

  test('test_schedule_time_property_rejects_impossible_clock_values', () {
    final Random random = seededRandom(1105);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int hour = random.nextInt(40) - 8;
      final int minute = random.nextInt(80) - 10;
      final bool isValid =
          hour >= 0 && hour < 24 && minute >= 0 && minute < 60;

      if (isValid) {
        expect(ScheduleTime(hour: hour, minute: minute).hour, hour);
        expect(HourlySchedule(minute: minute).minute, minute);
      } else {
        expect(
          () => ScheduleTime(hour: hour, minute: minute),
          throwsRangeError,
        );
      }
    }
  });

  test('test_run_copies_property_keep_identity_and_branch', () {
    final Random random = seededRandom(1108);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = pickOne(random, galleryRuns);
      final StepStatus status = pickOne(random, StepStatus.values);
      final RunStep step = run.steps.first.withStatus(status);
      final Run changed = run.withProgress(
        nextStatus: pickOne(random, RunStatus.values),
        nextSteps: <RunStep>[step],
        nextFinishedAt: galleryNow,
      );

      expect(step.status, status);
      expect(step.name, run.steps.first.name);
      expect(changed.id, run.id);
      expect(changed.worktreeBranch, run.worktreeBranch);
      expect(changed.steps.single.status, status);
    }
  });

  test('test_find_agent_property_finds_every_agent', () {
    final Random random = seededRandom(1110);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = pickOne(random, galleryWorkflows);
      final WorkflowAgent agent = pickOne(random, workflow.agents);
      expect(workflow.findAgent(agent.id).name, agent.name);
      expect(
        () => workflow.findAgent(WorkflowAgentId(randomText(random))),
        throwsStateError,
      );
    }
  });

  test('test_find_agent_if_present_property_null_only_when_missing', () {
    final Random random = seededRandom(1112);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = pickOne(random, galleryWorkflows);
      final WorkflowAgent agent = pickOne(random, workflow.agents);
      final WorkflowAgentId missingId = WorkflowAgentId(
        'gone-${randomText(random)}',
      );
      expect(workflow.findAgentIfPresent(agent.id), agent);
      expect(workflow.findAgentIfPresent(missingId), isNull);
    }
  });

  test('test_with_repositories_property_replaces_the_list', () {
    final Random random = seededRandom(1111);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Project project = Project(
        id: const ProjectId('project'),
        workspaceId: const WorkspaceId('workspace'),
        name: randomWordPhrase(random),
        repositories: const <Repository>[],
        approvalPolicy: randomInheritableApprovalPolicy(random),
      );
      final Repository repository = Repository(
        address: 'github.com/acme/${random.nextInt(99)}',
        defaultBranch: 'main',
        agentAccess: pickOne(random, AgentAccess.values),
      );
      final Project changed = project.withRepositories(<Repository>[
        repository,
      ]);

      expect(changed.repositories.single.address, repository.address);
      expect(changed.name, project.name);
      expect(changed.approvalPolicy, project.approvalPolicy);
    }
  });
}
