import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/skill_repository.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:flutter_test/flutter_test.dart';

void expectSkillUsageRepositoriesKept(
  AppDependencies dependencies, {
  required SkillRepository shownSkills,
  required WorkflowRepository shownWorkflows,
  required JobRepository shownJobs,
  required TaskRepository shownTasks,
}) {
  expect(shownSkills, same(dependencies.skillRepository));
  expect(shownWorkflows, same(dependencies.workflowRepository));
  expect(shownJobs, same(dependencies.jobRepository));
  expect(shownTasks, same(dependencies.taskRepository));
}
