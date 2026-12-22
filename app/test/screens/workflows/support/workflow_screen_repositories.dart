import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/runner_repository.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';

void expectScreenSharesWorkflowRepositories(
  AppDependencies dependencies, {
  required WorkflowRepository workflowRepository,
  required WorkspaceRepository workspaceRepository,
  required DeviceRepository deviceRepository,
  required RunnerRepository runnerRepository,
}) {
  expect(workflowRepository, same(dependencies.workflowRepository));
  expect(workspaceRepository, same(dependencies.workspaceRepository));
  expect(deviceRepository, same(dependencies.deviceRepository));
  expect(runnerRepository, same(dependencies.runnerRepository));
}
