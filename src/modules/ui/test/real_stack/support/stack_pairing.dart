import 'package:agent_orchestration/shared/bridge/codecs/pairing_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/pairing_commands.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'runner_device.dart';
import 'stack_waiting.dart';

Future<node.PairingRequestScreen> startPairingOnNode(
  WidgetTester tester, {
  required RealStack stack,
}) {
  return askNode(
    tester,
    () => stack.channel.execute(const node.StartPairingCommand()),
  );
}

Future<void> approvePairingIntoHomeWorkspace(
  WidgetTester tester, {
  required RealStack stack,
  required node.PairingRequestScreen session,
}) async {
  await askNode(
    tester,
    () => stack.channel.execute(
      node.ApprovePairingCommand(
        code: session.code,
        workspaceIds: <WorkspaceId>[stack.homeWorkspaceId],
      ),
    ),
  );
}

Future<void> finishApprovedJoin(
  WidgetTester tester, {
  required RunnerDevice device,
}) async {
  await waitUntilNodeAgrees(
    tester,
    description: 'the words on ${device.deviceName}',
    check: device.confirmShownJoinWords,
  );
  await waitUntilNodeAgrees(
    tester,
    description: 'the join of ${device.deviceName} approved',
    check: device.isApproved,
  );
}

Future<RunnerDevice> startPairedRunner(
  WidgetTester tester, {
  required RealStack stack,
}) async {
  final RunnerDevice runner = await stack.startRunner(
    tester,
    deviceName: runnerDeviceName,
  );
  final node.PairingRequestScreen session = await startPairingOnNode(
    tester,
    stack: stack,
  );
  await askNode(
    tester,
    () => runner.joinWithCode(
      serverAddress: stack.server.address,
      code: session.displayCode,
    ),
  );
  await approvePairingIntoHomeWorkspace(
    tester,
    stack: stack,
    session: session,
  );
  await finishApprovedJoin(tester, device: runner);
  return runner;
}
