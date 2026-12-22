import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/run_values.dart' as node;
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart'
    as node;

import 'real_stack.dart';
import 'runner_device.dart';
import 'task_steps.dart';

const String _publishingDetails = 'Commit it and push the branch.';

typedef PushApprovalStack = ({RealStack stack, RunnerDevice runner});

Future<PushApprovalStack> openStackAskingBeforePushes(
  WidgetTester tester,
) async {
  final RealStack stack = await RealStack.openWithAccount(tester);
  final RunnerDevice runner = await pairRunnerWithProject(
    tester,
    stack: stack,
    agentAccess: node.AgentAccess.pushAfterApproval,
  );
  await askBeforeCommandsInHomeWorkspace(tester, stack: stack);
  return (stack: stack, runner: runner);
}

Future<void> startPublishingTask(
  WidgetTester tester, {
  required RealStack stack,
  required String title,
}) async {
  await startNewTaskNow(tester, title: title, details: _publishingDetails);
  await waitUntilRunStatus(
    tester,
    stack: stack,
    title: title,
    status: node.RunStatus.waitingForApproval,
  );
}
