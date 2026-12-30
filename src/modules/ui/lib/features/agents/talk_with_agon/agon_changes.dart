import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/rule_repository.dart';

JsonObject _describeFolder(CheckedFolder folder) {
  return <String, Object?>{
    'address': folder.repository.address,
    'default_branch': folder.repository.defaultBranch,
    'has_started_git': folder.hasStartedGit,
  };
}

WorkspaceId _readWorkspaceId(JsonObject arguments) {
  return readField(arguments, 'workspace_id', decodeWorkspaceId);
}

RunId _readRunId(JsonObject arguments) {
  return readField(arguments, 'run_id', decodeRunId);
}

Future<JsonObject?> checkLocalFolder(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final CheckedFolder folder = await dependencies.deviceRepository
      .checkLocalFolder(readField(arguments, 'path', decodeText));
  return _describeFolder(folder);
}

Future<JsonObject?> createLocalFolder(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final CheckedFolder folder = await dependencies.deviceRepository
      .createLocalFolder(
        parent: readField(arguments, 'parent', decodeText),
        name: readField(arguments, 'name', decodeText),
      );
  return _describeFolder(folder);
}

Future<JsonObject?> createWorkspace(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final Workspace created = await dependencies.workspaceRepository
      .createWorkspace(name: readField(arguments, 'name', decodeText));
  return <String, Object?>{'id': created.id.value};
}

Future<JsonObject?> renameWorkspace(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  await dependencies.workspaceRepository.renameWorkspace(
    workspaceId: _readWorkspaceId(arguments),
    name: readField(arguments, 'name', decodeText),
  );
  return null;
}

Future<JsonObject?> changeApprovalPolicy(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  await dependencies.workspaceRepository.changeApprovalPolicy(
    workspaceId: _readWorkspaceId(arguments),
    approvalPolicy: readField(
      arguments,
      'approval_policy',
      ApprovalPolicy.decode,
    ),
  );
  return null;
}

Future<JsonObject?> deleteWorkspace(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  await dependencies.workspaceRepository.deleteWorkspace(
    _readWorkspaceId(arguments),
  );
  return null;
}

Future<Run> startTask(AppDependencies dependencies, JsonObject arguments) {
  return dependencies.taskRepository.startTask(
    readField(arguments, 'task_id', decodeTaskId),
  );
}

Future<Run> retryRun(AppDependencies dependencies, JsonObject arguments) {
  return dependencies.taskRepository.retryRun(_readRunId(arguments));
}

Future<Run> cancelRun(AppDependencies dependencies, JsonObject arguments) {
  return dependencies.taskRepository.cancelRun(_readRunId(arguments));
}

Future<JsonObject?> discardWorkflowChange(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  await dependencies.workflowRepository.discardChange(
    readField(arguments, 'workflow_id', decodeWorkflowId),
  );
  return null;
}

Future<JsonObject?> undoSkillChange(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  await dependencies.skillRepository.undoLatestAgentChange(
    readField(arguments, 'skill_id', decodeSkillId),
  );
  return null;
}

Future<JsonObject?> switchRule(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  final RuleRepository rules = dependencies.ruleRepository;
  final RuleId ruleId = readField(arguments, 'rule_id', decodeRuleId);
  final bool enabled = readField(arguments, 'enabled', decodeFlag);
  if (enabled) {
    await rules.turnRuleOn(ruleId);
  } else {
    await rules.turnRuleOff(ruleId);
  }
  return null;
}

Future<JsonObject?> buildRunnerImage(
  AppDependencies dependencies,
  JsonObject arguments,
) async {
  await dependencies.runnerRepository.buildRunnerImage();
  return null;
}
