import 'dart:math';

import 'package:agent_orchestration/features/tasks/start_task/task_agent.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_state_icon.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/live_task_world.dart';
import '../../../shared/bridge/support/random_agent_choice_json.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_tasks.dart';
import '../../../support/random_inputs.dart';

void main() {
  test('test_find_task_agent_property_one_agent_tasks_name_their_agent', () {
    final Random random = seededRandom(1142061);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentChoice choice = randomAgentChoice(random);
      final Task task = Task.fromDraft(
        id: const TaskId('task-one-agent'),
        draft: buildLiveTask(title: 'One agent', status: TaskStatus.toDo)
            .toDraft()
            .withDoer(
              OneAgentDoer(
                choice.agent,
                model: choice.model,
                effort: choice.effort,
              ),
            ),
        schedule: null,
        status: TaskStatus.toDo,
        createdAt: galleryNow,
      );

      final AgentChoice? found = findTaskAgent(
        listed: ListedTask(
          task: task,
          latestRun: null,
          approvals: const <ApprovalRequest>[],
          questions: const <OpenPersonStep>[],
          keptBranches: const <KeptBranch>[],
        ),
        workflows: const <Workflow>[],
      );

      expect(found, choice);
    }
  });

  test('test_task_draft_with_property_changes_only_the_named_part', () {
    final Random random = seededRandom(1142062);
    for (int i = 0; i < propertyIterations; i += 1) {
      final TaskDraft draft = pickOne(random, galleryTasks).toDraft();
      final AgentPlace place = pickOne(random, AgentPlace.values);
      final ApprovalPolicy policy = pickOne(random, ApprovalPolicy.values);

      final TaskDraft changed = draft
          .withPlace(place)
          .withRunner(const AnyFreeRunner())
          .withApprovalPolicy(policy);

      expect(changed.agentPlace, place);
      expect(changed.approvalPolicy, policy);
      expect(changed.runsOn, const AnyFreeRunner());
      expect(changed.title, draft.title);
      expect(changed.details, draft.details);
      expect(changed.projectId, draft.projectId);
      expect(changed.doer, draft.doer);
      expect(changed.skills, draft.skills);
      expect(changed.usesAutomaticSkills, draft.usesAutomaticSkills);
    }
  });

  test('test_agent_choice_with_property_changes_only_the_named_part', () {
    final Random random = seededRandom(1142063);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgentChoice first = randomAgentChoice(random);
      final AgentChoice second = randomAgentChoice(random);

      final AgentChoice changed = first
          .withModel(second.model)
          .withEffort(second.effort);

      expect(changed.agent, first.agent);
      expect(changed.model, second.model);
      expect(changed.effort, second.effort);
    }
  });

  test('test_build_task_state_icon_property_open_requests_ask_for_you', () {
    final Random random = seededRandom(1142064);
    for (int i = 0; i < propertyIterations; i += 1) {
      final TaskStatus status = pickOne(random, TaskStatus.values);
      final bool isAsked = random.nextBool();
      final ListedTask listed = ListedTask(
        task: buildLiveTask(title: 'Asked', status: status),
        latestRun: null,
        approvals: <ApprovalRequest>[if (isAsked) buildLiveApproval('Asked')],
        questions: const <OpenPersonStep>[],
        keptBranches: const <KeptBranch>[],
      );

      final RowLead icon = buildTaskStateIcon(listed);

      final bool needsPerson =
          isAsked || status == TaskStatus.waitingForApproval;
      expect(icon.icon == AppIconKind.person, needsPerson);
      if (!isAsked) {
        expect(icon.icon, buildTaskStatusIcon(status).icon);
      }
    }
  });
}
