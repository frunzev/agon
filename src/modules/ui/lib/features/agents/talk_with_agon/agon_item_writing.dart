import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/task.dart'
    show JobDraft, TaskDraft;
import 'package:agent_orchestration/shared/data/node_backed/mapping/workspace_mapping.dart';

const String _unsavedWorkflowId = 'unsaved';

TaskDraft _readTaskDraft(JsonObject arguments) {
  final JsonObject fields = readField(arguments, 'task', decodeObject);
  return readDraftedWorkFields(fields).toTaskDraft();
}

JobDraft _readJobDraft(JsonObject arguments) {
  return JobDraft(
    task: _readTaskDraft(arguments),
    schedule: readField(arguments, 'schedule', decodeSchedule),
  );
}

TaskId _readTaskId(JsonObject arguments) {
  return readField(arguments, 'task_id', decodeTaskId);
}

Future<String> createTask(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final TaskStart start = readField(arguments, 'start', TaskStart.decode);
  final Task created = await dependencies.taskRepository.createTask(
    _readTaskDraft(arguments),
  );
  if (start == TaskStart.now) {
    await startCreatedTask(
      taskRepository: dependencies.taskRepository,
      taskId: created.id,
    );
  }
  return created.id.value;
}

Future<String> updateTask(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Task updated = await dependencies.taskRepository.updateTask(
    _readTaskId(arguments),
    _readTaskDraft(arguments),
  );
  return updated.id.value;
}

Future<String> createJob(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Task created = await dependencies.jobRepository.createJob(
    _readJobDraft(arguments),
  );
  return created.id.value;
}

Future<String> updateJob(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Task updated = await dependencies.jobRepository.updateJob(
    _readTaskId(arguments),
    _readJobDraft(arguments),
  );
  return updated.id.value;
}

Repository readRepository(Object? json) {
  return mapRepositoryFromNode(node.Repository.fromJson(json));
}

ProjectId _readProjectId(JsonObject arguments) {
  return readField(arguments, 'project_id', decodeProjectId);
}

Future<String> createProject(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Project created = await dependencies.projectRepository.createProject(
    ProjectDraft(
      workspaceId: readField(arguments, 'workspace_id', decodeWorkspaceId),
      name: readField(arguments, 'name', decodeText),
      repositories: readListField(arguments, 'repositories', readRepository),
      approvalPolicy: readOptionalField(
        arguments,
        'approval_policy',
        ApprovalPolicy.decode,
      ),
    ),
  );
  return created.id.value;
}

ApprovalPolicy? _decodeProjectPolicy(Object? json) {
  if (json == null) {
    return null;
  }
  return ApprovalPolicy.decode(json);
}

Future<String> updateProject(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Project updated = await dependencies.projectRepository.updateProject(
    _readProjectId(arguments),
    name: readField(arguments, 'name', decodeText),
    approvalPolicy: readField(
      arguments,
      'approval_policy',
      _decodeProjectPolicy,
    ),
  );
  return updated.id.value;
}

Future<String> addRepository(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Project changed = await dependencies.projectRepository.addRepository(
    _readProjectId(arguments),
    readField(arguments, 'repository', readRepository),
  );
  return changed.id.value;
}

Future<String> updateRepository(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Project changed = await dependencies.projectRepository
      .updateRepository(
        _readProjectId(arguments),
        readField(arguments, 'repository', readRepository),
      );
  return changed.id.value;
}

Future<String> removeRepository(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Project changed = await dependencies.projectRepository
      .removeRepository(
        _readProjectId(arguments),
        readField(arguments, 'address', decodeText),
      );
  return changed.id.value;
}

Future<String> createWorkflow(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Workflow unsaved = decodeWorkflow(<String, Object?>{
    ...arguments,
    'id': _unsavedWorkflowId,
  });
  final Workflow created = await dependencies.workflowRepository
      .createWorkflow(unsaved);
  return created.id.value;
}

Future<String> saveWorkflow(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Workflow saved = await dependencies.workflowRepository.saveWorkflow(
    readField(arguments, 'workflow', decodeWorkflow),
  );
  return saved.id.value;
}

Future<String> createSkill(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Skill created = await dependencies.skillRepository.createSkill(
    readSkillDraftFields(arguments),
  );
  return created.id.value;
}

Future<String> updateSkill(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Skill updated = await dependencies.skillRepository.updateSkill(
    readField(arguments, 'skill_id', decodeSkillId),
    readSkillDraftFields(arguments),
  );
  return updated.id.value;
}

Future<String> createRule(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Rule created = await dependencies.ruleRepository.createRule(
    readRuleDraftFields(arguments),
  );
  return created.id.value;
}

Future<String> updateRule(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Rule updated = await dependencies.ruleRepository.updateRule(
    readField(arguments, 'rule_id', decodeRuleId),
    readRuleDraftFields(arguments),
  );
  return updated.id.value;
}
