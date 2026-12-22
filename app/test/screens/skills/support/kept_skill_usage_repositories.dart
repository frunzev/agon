import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/repository/job_repository.dart';
import 'package:agent_orchestration/data/repository/skill_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';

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
