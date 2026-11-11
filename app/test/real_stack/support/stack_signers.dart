import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/catalog_views.dart' as node;
import 'package:agent_orchestration/bridge/codecs/pairing_values.dart' as node;
import 'package:agent_orchestration/bridge/commands/device_commands.dart'
    as node;
import 'package:agent_orchestration/bridge/commands/pairing_commands.dart'
    as node;
import 'package:agent_orchestration/data/models/identifiers.dart';

import 'real_stack.dart';
import 'runner_device.dart';
import 'stack_waiting.dart';

const String signerDeviceName = 'mac-mini';
const String _signerRole = 'client_and_runner';

final class PairedSigner {
  const PairedSigner({required this.device, required this.deviceId});

  final RunnerDevice device;
  final DeviceId deviceId;

  Future<void> signWorkflow(WorkflowId workflowId) async {
    await device.node.run(<String, Object?>{
      'command': 'sign_workflow',
      'workflow_id': workflowId.value,
    });
  }
}

Future<DeviceId> _findSignerDeviceId(RealStack stack) async {
  final List<node.DeviceView> devices = await stack.channel.execute(
    const node.ListDevicesCommand(),
  );
  for (final node.DeviceView listed in devices) {
    if (listed.device.name == signerDeviceName) {
      return listed.device.id;
    }
  }
  throw TestFailure('The node does not list device $signerDeviceName');
}

Future<PairedSigner> startPairedSigner(
  WidgetTester tester, {
  required RealStack stack,
}) async {
  final RunnerDevice signer = await stack.startRunner(
    tester,
    deviceName: signerDeviceName,
  );
  final node.StartedPairing started = await askNode(
    tester,
    () => stack.channel.execute(const node.StartPairingCommand()),
  );
  final node.PairingRequestScreen session = started.screen;
  await askNode(
    tester,
    () => signer.node.run(<String, Object?>{
      'command': 'join_with_code',
      'server_address': stack.server.address,
      'code': session.displayCode,
      'device_name': signerDeviceName,
      'role': _signerRole,
    }),
  );
  await askNode(
    tester,
    () => stack.channel.execute(
      node.ApprovePairingCommand(
        code: session.code,
        workspaceIds: <WorkspaceId>[stack.homeWorkspaceId],
      ),
    ),
  );
  await waitUntilNodeAgrees(
    tester,
    description: 'the signing device join approved',
    check: signer.isApproved,
  );

  final DeviceId deviceId = await askNode(
    tester,
    () => _findSignerDeviceId(stack),
  );
  return PairedSigner(device: signer, deviceId: deviceId);
}

Future<void> revokeDeviceOnNode(
  WidgetTester tester, {
  required RealStack stack,
  required DeviceId deviceId,
}) {
  return askNode(
    tester,
    () => stack.channel.execute(node.RevokeDeviceCommand(deviceId: deviceId)),
  );
}
