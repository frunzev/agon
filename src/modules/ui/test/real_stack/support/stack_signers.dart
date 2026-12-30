import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/pairing_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'runner_device.dart';
import 'stack_pairing.dart';
import 'stack_waiting.dart';

const String signerDeviceName = 'mac-mini';
const String _signerRole = 'client_and_runner';

final class PairedSigner {
  const PairedSigner({required this.device, required this.deviceId});

  final RunnerDevice device;
  final DeviceId deviceId;

  Future<void> signWorkflow(node.WorkflowView shown) async {
    await device.node.run(<String, Object?>{
      'command': 'sign_workflow',
      'workflow_id': shown.workflow.id.value,
      'fingerprint': shown.fingerprint,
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
  final node.PairingRequestScreen session = await startPairingOnNode(
    tester,
    stack: stack,
  );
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
  await approvePairingIntoHomeWorkspace(
    tester,
    stack: stack,
    session: session,
  );
  await finishApprovedJoin(tester, device: signer);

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
