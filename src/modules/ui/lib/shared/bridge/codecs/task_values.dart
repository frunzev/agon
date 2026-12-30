import 'package:agent_orchestration/shared/bridge/codecs/agent_choice_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/agent_subscription_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/data/models/drafted_work.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

export 'package:agent_orchestration/shared/data/models/task.dart'
    show OneAgentDoer, Task, TaskDoer, TaskStatus, WorkflowDoer;

enum TaskStart implements WireNamed {
  now('now'),
  later('later');

  TaskStart(this.wireName);

  @override
  final String wireName;

  static TaskStart decode(Object? json) => decodeWireName(values, json);
}

const String _oneAgentKind = 'one_agent';
const String _workflowKind = 'workflow';

TaskDoer decodeTaskDoer(Object? json) {
  final JsonObject fields = decodeObject(json);
  final String kind = readField(fields, 'kind', decodeText);

  return switch (kind) {
    _oneAgentKind => OneAgentDoer(
      readField(fields, 'agent', AgentKind.decode),
      subscriptionNumber: readSubscriptionNumber(fields),
      model: readAgentModel(fields),
      effort: readAgentEffort(fields),
    ),
    _workflowKind => WorkflowDoer(
      readField(fields, 'workflow_id', decodeWorkflowId),
    ),
    _ => throw FormatException('unknown task doer $kind'),
  };
}

JsonObject encodeTaskDoer(TaskDoer doer) {
  return switch (doer) {
    OneAgentDoer(:final AgentChoice choice) => <String, Object?>{
      'kind': _oneAgentKind,
      ...encodeAgentChoice(choice),
    },
    WorkflowDoer(:final WorkflowId workflowId) => <String, Object?>{
      'kind': _workflowKind,
      'workflow_id': workflowId.value,
    },
  };
}

DraftedWork readDraftedWorkFields(JsonObject fields) {
  return DraftedWork(
    title: readField(fields, 'title', decodeText),
    details: readField(fields, 'details', decodeText),
    projectId: readOptionalField(fields, 'project_id', decodeProjectId),
    doer: readField(fields, 'doer', decodeTaskDoer),
    runsOn: readField(fields, 'runs_on', decodeRunnerTarget),
    agentPlace: readField(fields, 'agent_place', AgentPlace.decode),
    skills: readListField(fields, 'skills', decodeSkillId),
    usesAutomaticSkills: readField(
      fields,
      'uses_automatic_skills',
      decodeFlag,
    ),
    approvalPolicy: readOptionalField(
      fields,
      'approval_policy',
      ApprovalPolicy.decode,
    ),
    schedule: readOptionalField(fields, 'schedule', decodeSchedule),
  );
}

Task decodeTask(Object? json) {
  final JsonObject fields = decodeObject(json);
  final DraftedWork work = readDraftedWorkFields(fields);
  if (work.projectId == null) {
    throw const FormatException('a task needs a project_id');
  }

  return Task.fromDraft(
    id: readField(fields, 'id', decodeTaskId),
    draft: work.toTaskDraft(),
    schedule: work.schedule,
    status: readField(fields, 'status', TaskStatus.decode),
    createdAt: readField(fields, 'created_at', decodeMoment),
    savedBy: readOptionalField(fields, 'saved_by', decodeDeviceId),
  );
}

JsonObject encodeTask(Task task) {
  final Schedule? schedule = task.schedule;
  return <String, Object?>{
    'id': task.id.value,
    'title': task.title,
    'details': task.details,
    'project_id': task.projectId.value,
    'doer': encodeTaskDoer(task.doer),
    'runs_on': encodeRunnerTarget(task.runsOn),
    'agent_place': task.agentPlace.wireName,
    'skills': task.skills,
    'uses_automatic_skills': task.usesAutomaticSkills,
    'approval_policy': task.approvalPolicy?.wireName,
    'schedule': schedule == null ? null : encodeSchedule(schedule),
    'status': task.status.wireName,
    'created_at': encodeMoment(task.createdAt),
    'saved_by': ?task.savedBy?.value,
  };
}

final class TaskSummary implements JsonEncodable {
  const TaskSummary({
    required this.toDo,
    required this.running,
    required this.waitingForApproval,
    required this.failed,
    required this.done,
  });

  factory TaskSummary.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return TaskSummary(
      toDo: readField(fields, 'to_do', decodeCount),
      running: readField(fields, 'running', decodeCount),
      waitingForApproval: readField(
        fields,
        'waiting_for_approval',
        decodeCount,
      ),
      failed: readField(fields, 'failed', decodeCount),
      done: readField(fields, 'done', decodeCount),
    );
  }

  final int toDo;
  final int running;
  final int waitingForApproval;
  final int failed;
  final int done;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'to_do': toDo,
      'running': running,
      'waiting_for_approval': waitingForApproval,
      'failed': failed,
      'done': done,
    };
  }
}
