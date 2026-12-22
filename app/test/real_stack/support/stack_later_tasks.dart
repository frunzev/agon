import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/approval_values.dart'
    as node;
import 'package:agent_orchestration/bridge/codecs/device_values.dart' as node;
import 'package:agent_orchestration/bridge/codecs/task_values.dart' as node;
import 'package:agent_orchestration/bridge/codecs/workflow_values.dart'
    as node;
import 'package:agent_orchestration/bridge/commands/task_commands.dart'
    as node;
import 'package:agent_orchestration/bridge/node/runner_settings.dart' as node;
import 'package:agent_orchestration/data/models/identifiers.dart';

import 'real_stack.dart';
import 'stack_waiting.dart';

Future<node.Task> createTaskForLater(
  WidgetTester tester, {
  required RealStack stack,
  required ProjectId projectId,
  required String title,
}) async {
  final node.CreateTaskCommand command = node.CreateTaskCommand(
    task: node.TaskArguments(
      workspaceId: stack.homeWorkspaceId,
      projectId: projectId,
      title: title,
      details: '',
      doer: const node.OneAgentDoer(node.AgentKind.claudeCode),
      runsOn: const node.AnyFreeRunner(),
      agentPlace: node.AgentPlace.localProcess,
      skills: const <SkillId>[],
      usesAutomaticSkills: true,
      approvalPolicy: node.ApprovalPolicy.askBeforeRiskyActions,
    ),
    start: node.TaskStart.later,
  );
  return await askNode(tester, () => stack.channel.execute(command));
}
