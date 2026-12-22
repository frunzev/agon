import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/repository/approval_repository.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';

void expectKeepsWorkDependencies(
  AppDependencies dependencies, {
  required TaskRepository taskRepository,
  required WorkflowRepository workflowRepository,
  required ProjectRepository projectRepository,
  required DeviceRepository deviceRepository,
  required ApprovalRepository approvalRepository,
  required Clock clock,
}) {
  expect(identical(taskRepository, dependencies.taskRepository), isTrue);
  expect(
    identical(workflowRepository, dependencies.workflowRepository),
    isTrue,
  );
  expect(identical(projectRepository, dependencies.projectRepository), isTrue);
  expect(identical(deviceRepository, dependencies.deviceRepository), isTrue);
  expect(
    identical(approvalRepository, dependencies.approvalRepository),
    isTrue,
  );
  expect(identical(clock, dependencies.clock), isTrue);
}
