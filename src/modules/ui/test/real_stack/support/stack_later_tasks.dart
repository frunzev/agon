import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/task_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'stack_node_commands.dart';
import 'stack_site_projects.dart';

const node.TaskDoer claudeCodeDoer = node.OneAgentDoer(
  node.AgentKind.claudeCode,
);

typedef StackWithTask = ({RealStack stack, node.Task task});

node.TaskArguments buildAgentTask({
  required RealStack stack,
  required ProjectId projectId,
  required String title,
  required String details,
  required node.TaskDoer doer,
  required node.AgentPlace agentPlace,
}) {
  return node.TaskArguments(
    workspaceId: stack.homeWorkspaceId,
    projectId: projectId,
    title: title,
    details: details,
    doer: doer,
    runsOn: const node.AnyFreeRunner(),
    agentPlace: agentPlace,
    skills: const <SkillId>[],
    usesAutomaticSkills: true,
    approvalPolicy: null,
  );
}

Future<StackWithTask> openStackWithLaterTask(
  WidgetTester tester, {
  required String title,
  required String details,
}) async {
  final StackWithProject opened = await openStackWithSiteProject(tester);
  final node.Task task = await executeOnNode(
    tester,
    stack: opened.stack,
    command: node.CreateTaskCommand(
      task: buildAgentTask(
        stack: opened.stack,
        projectId: opened.project.id,
        title: title,
        details: details,
        doer: claudeCodeDoer,
        agentPlace: node.AgentPlace.localProcess,
      ),
      start: node.TaskStart.later,
    ),
  );
  return (stack: opened.stack, task: task);
}
