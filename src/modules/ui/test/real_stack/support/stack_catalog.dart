import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/project_commands.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'stack_waiting.dart';

const String _defaultBranch = 'main';

Future<node.Project> createProjectOnNode(
  WidgetTester tester, {
  required RealStack stack,
  required String projectName,
  required String repositoryAddress,
}) {
  final node.CreateProjectCommand command = node.CreateProjectCommand(
    workspaceId: stack.homeWorkspaceId,
    projectName: projectName,
    repositories: <node.Repository>[
      node.Repository(
        address: repositoryAddress,
        defaultBranch: _defaultBranch,
        agentAccess: node.AgentAccess.pushAfterApproval,
      ),
    ],
    approvalPolicy: null,
  );

  return askNode(tester, () => stack.channel.execute(command));
}

ProjectId findOnlyProjectId(RealStack stack) {
  return stack.dependencies.projectRepository
      .listProjects(stack.homeWorkspaceId)
      .single
      .id;
}
