import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/wire_named.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter/foundation.dart';

@immutable
sealed class TaskDoer {
  const TaskDoer();
}

final class OneAgentDoer extends TaskDoer {
  const OneAgentDoer(
    this.agent, {
    this.subscriptionNumber = firstSubscriptionNumber,
    this.model,
    this.effort,
  });

  final AgentKind agent;
  final int subscriptionNumber;
  final String? model;
  final AgentEffort? effort;

  AgentChoice get choice {
    return AgentChoice(
      agent: agent,
      subscriptionNumber: subscriptionNumber,
      model: model,
      effort: effort,
    );
  }

  @override
  bool operator ==(Object other) {
    return other is OneAgentDoer && other.choice == choice;
  }

  @override
  int get hashCode => choice.hashCode;
}

final class WorkflowDoer extends TaskDoer {
  const WorkflowDoer(this.workflowId);

  final WorkflowId workflowId;

  @override
  bool operator ==(Object other) {
    return other is WorkflowDoer && other.workflowId == workflowId;
  }

  @override
  int get hashCode => workflowId.hashCode;
}

enum TaskStatus implements WireNamed {
  toDo('to_do'),
  running('running'),
  waitingForApproval('waiting_for_approval'),
  failed('failed'),
  done('done');

  TaskStatus(this.wireName);

  @override
  final String wireName;

  static TaskStatus decode(Object? json) => decodeWireName(values, json);
}

final class TaskDraft {
  TaskDraft({
    required this.title,
    required this.details,
    required this.projectId,
    required this.doer,
    required this.runsOn,
    required this.agentPlace,
    required List<SkillId> skills,
    required this.usesAutomaticSkills,
    required this.approvalPolicy,
  }) : skills = List<SkillId>.unmodifiable(skills);

  final String title;
  final String details;
  final ProjectId projectId;
  final TaskDoer doer;
  final RunnerTarget runsOn;
  final AgentPlace agentPlace;
  final List<SkillId> skills;
  final bool usesAutomaticSkills;
  final ApprovalPolicy? approvalPolicy;

  TaskDraft withDoer(TaskDoer nextDoer) {
    return TaskDraft(
      title: title,
      details: details,
      projectId: projectId,
      doer: nextDoer,
      runsOn: runsOn,
      agentPlace: agentPlace,
      skills: skills,
      usesAutomaticSkills: usesAutomaticSkills,
      approvalPolicy: approvalPolicy,
    );
  }

  TaskDraft withRunner(RunnerTarget nextRunsOn) {
    return TaskDraft(
      title: title,
      details: details,
      projectId: projectId,
      doer: doer,
      runsOn: nextRunsOn,
      agentPlace: agentPlace,
      skills: skills,
      usesAutomaticSkills: usesAutomaticSkills,
      approvalPolicy: approvalPolicy,
    );
  }

  TaskDraft withPlace(AgentPlace nextAgentPlace) {
    return TaskDraft(
      title: title,
      details: details,
      projectId: projectId,
      doer: doer,
      runsOn: runsOn,
      agentPlace: nextAgentPlace,
      skills: skills,
      usesAutomaticSkills: usesAutomaticSkills,
      approvalPolicy: approvalPolicy,
    );
  }

  TaskDraft withApprovalPolicy(ApprovalPolicy? nextApprovalPolicy) {
    return TaskDraft(
      title: title,
      details: details,
      projectId: projectId,
      doer: doer,
      runsOn: runsOn,
      agentPlace: agentPlace,
      skills: skills,
      usesAutomaticSkills: usesAutomaticSkills,
      approvalPolicy: nextApprovalPolicy,
    );
  }
}

final class JobDraft {
  const JobDraft({required this.task, required this.schedule});

  final TaskDraft task;
  final Schedule schedule;
}

final class Task {
  Task.fromDraft({
    required this.id,
    required TaskDraft draft,
    required this.schedule,
    required this.status,
    required this.createdAt,
    this.savedBy,
  }) : title = draft.title,
       details = draft.details,
       projectId = draft.projectId,
       doer = draft.doer,
       runsOn = draft.runsOn,
       agentPlace = draft.agentPlace,
       skills = draft.skills,
       usesAutomaticSkills = draft.usesAutomaticSkills,
       approvalPolicy = draft.approvalPolicy;

  final TaskId id;
  final String title;
  final String details;
  final ProjectId projectId;
  final TaskDoer doer;
  final RunnerTarget runsOn;
  final AgentPlace agentPlace;
  final List<SkillId> skills;
  final bool usesAutomaticSkills;
  final ApprovalPolicy? approvalPolicy;
  final Schedule? schedule;
  final TaskStatus status;
  final DateTime createdAt;
  final DeviceId? savedBy;

  TaskDraft toDraft() {
    return TaskDraft(
      title: title,
      details: details,
      projectId: projectId,
      doer: doer,
      runsOn: runsOn,
      agentPlace: agentPlace,
      skills: skills,
      usesAutomaticSkills: usesAutomaticSkills,
      approvalPolicy: approvalPolicy,
    );
  }
}
