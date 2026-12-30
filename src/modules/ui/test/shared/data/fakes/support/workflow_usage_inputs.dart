import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

import '../../../../support/random_inputs.dart';
import '../../../../support/sample_records.dart';

const WorkflowId unlistedWorkflowId = WorkflowId('unlisted-workflow');

Task buildWorkWithDoer(
  Random random, {
  required String identifier,
  required TaskDoer doer,
  required Schedule? schedule,
}) {
  final TaskDraft base = randomTaskDraft(random);
  final TaskDraft draft = TaskDraft(
    title: base.title,
    details: base.details,
    projectId: base.projectId,
    doer: doer,
    runsOn: base.runsOn,
    agentPlace: base.agentPlace,
    skills: base.skills,
    usesAutomaticSkills: base.usesAutomaticSkills,
    approvalPolicy: base.approvalPolicy,
  );
  return Task.fromDraft(
    id: TaskId(identifier),
    draft: draft,
    schedule: schedule,
    status: TaskStatus.toDo,
    createdAt: randomUtcMoment(random),
  );
}

TaskDoer randomDoerAmong(Random random, List<WorkflowId> workflowIds) {
  if (random.nextInt(3) == 0) {
    return OneAgentDoer(pickOne(random, AgentKind.values));
  }
  final List<WorkflowId> candidates = <WorkflowId>[
    ...workflowIds,
    unlistedWorkflowId,
  ];
  return WorkflowDoer(pickOne(random, candidates));
}
