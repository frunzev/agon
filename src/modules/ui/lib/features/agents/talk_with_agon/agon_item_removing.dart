import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';

Future<void> deleteTask(AppDependencies dependencies, JsonObject arguments) {
  return dependencies.taskRepository.deleteTask(
    readField(arguments, 'task_id', decodeTaskId),
  );
}

Future<void> deleteJob(AppDependencies dependencies, JsonObject arguments) {
  return dependencies.jobRepository.deleteJob(
    readField(arguments, 'task_id', decodeTaskId),
  );
}

Future<void> deleteProject(
  AppDependencies dependencies,
  JsonObject arguments,
) {
  return dependencies.projectRepository.deleteProject(
    readField(arguments, 'project_id', decodeProjectId),
  );
}

Future<void> deleteWorkflow(
  AppDependencies dependencies,
  JsonObject arguments,
) {
  return dependencies.workflowRepository.deleteWorkflow(
    readField(arguments, 'workflow_id', decodeWorkflowId),
  );
}

Future<void> deleteSkill(AppDependencies dependencies, JsonObject arguments) {
  return dependencies.skillRepository.deleteSkill(
    readField(arguments, 'skill_id', decodeSkillId),
  );
}

Future<void> deleteRule(AppDependencies dependencies, JsonObject arguments) {
  return dependencies.ruleRepository.deleteRule(
    readField(arguments, 'rule_id', decodeRuleId),
  );
}
