import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';

import '../../../../support/rules/default_protected_patterns.dart';
import 'simulated_node_replies.dart';
import 'simulated_protected_files.dart';
import 'simulated_runner_status.dart';

const String simulatedPairingCode = '4F7K2Q9XMD';
const String simulatedDisplayCode = '4F7K2-Q9XMD';
const String simulatedServerAddress = 'http://127.0.0.1:7070';
const String simulatedApproverId = 'simulated-approver';
const String simulatedApproverName = 'office-mac';
const List<int> simulatedJoiningKey = <int>[9, 8, 7];
const List<String> simulatedWords = <String>['amber', 'cedar', 'lunar', 'oak'];
const List<String> simulatedRunnerLabels = <String>['mac', 'gpu'];
const int simulatedPollsBeforeReveal = 1;

final class SimulatedPairingNode {
  SimulatedPairingNode({
    required this.startedAt,
    required this.expiresAt,
    required this.pollsBeforeJoin,
    required this.joinPollsBeforeAnswer,
    required this.joinAnswer,
    this.runnerLabels = simulatedRunnerLabels,
  });

  final String startedAt;
  final String expiresAt;
  final int pollsBeforeJoin;
  final int joinPollsBeforeAnswer;
  final String joinAnswer;
  final List<String> runnerLabels;
  final List<Map<String, Object?>> devices = <Map<String, Object?>>[];
  final List<Object?> approvedWorkspaceIds = <Object?>[];
  int pairingRequestPollCount = 0;
  int joinStatusPollCount = 0;
  int rejectedCount = 0;
  final List<Object?> cancelledCodes = <Object?>[];
  final List<Object?> joinServerAddresses = <Object?>[];
  bool hasAccount = false;
  String? joinedDeviceName;
  String? joinedRole;

  late final NodeCommandChannel channel = buildSimulatedChannel(answer);

  late final Map<String, SimulatedHandler> _handlers =
      <String, SimulatedHandler>{
        'start_pairing': _startPairing,
        'pairing_request': _readPairingRequest,
        'approve_pairing': _approvePairing,
        'reject_pairing': _rejectPairing,
        'cancel_pairing': _cancelPairing,
        'list_devices': _listDevices,
        'join_with_code': _joinWithCode,
        'join_status': _readJoinStatus,
        'create_hosted_account': _createHostedAccount,
        'status': _readStatus,
      };

  String answer(String inputJson) {
    return answerSimulatedCommand(
      inputJson: inputJson,
      handlers: _handlers,
      failingCommands: const <String>{},
    );
  }

  Object? _startPairing(SimulatedCommand command) {
    pairingRequestPollCount = 0;
    return _buildPairingScreen(joining: null);
  }

  Object? _readPairingRequest(SimulatedCommand command) {
    _requirePairingCode(command);
    if (cancelledCodes.contains(command['code'])) {
      throw const SimulatedNodeFailure(
        'the app server answered 404: the pairing session ended',
      );
    }
    pairingRequestPollCount += 1;
    final bool hasJoined = pairingRequestPollCount > pollsBeforeJoin;
    return _buildPairingScreen(joining: hasJoined ? _joiningJson : null);
  }

  Object? _approvePairing(SimulatedCommand command) {
    _requirePairingCode(command);
    approvedWorkspaceIds.addAll(command['workspace_ids']! as List<Object?>);
    devices.add(
      buildSimulatedDeviceJson(
        deviceId: 'joined-${devices.length}',
        name: 'joining-phone',
        sealingPublicKey: simulatedJoiningKey,
        approvedBy: simulatedApproverId,
      ),
    );
    return null;
  }

  Object? _rejectPairing(SimulatedCommand command) {
    _requirePairingCode(command);
    rejectedCount += 1;
    return null;
  }

  Object? _cancelPairing(SimulatedCommand command) {
    _requirePairingCode(command);
    cancelledCodes.add(command['code']);
    return null;
  }

  Object? _listDevices(SimulatedCommand command) {
    final Map<String, Object?> approver = buildSimulatedDeviceJson(
      deviceId: simulatedApproverId,
      name: simulatedApproverName,
      sealingPublicKey: const <int>[1],
      approvedBy: null,
    );
    return <Object?>[
      for (final Map<String, Object?> device in <Map<String, Object?>>[
        approver,
        ...devices,
      ])
        <String, Object?>{
          'device': device,
          'is_this_device': device['id'] == simulatedApproverId,
          'peer_address_verified': false,
          'workspace_names': <String>[],
        },
    ];
  }

  Object? _joinWithCode(SimulatedCommand command) {
    joinStatusPollCount = 0;
    joinServerAddresses.add(command['server_address']);
    joinedDeviceName = command['device_name']! as String;
    joinedRole = command['role']! as String;
    return <String, Object?>{
      'join_id': 'join-1',
      'display_code': simulatedDisplayCode,
    };
  }

  Object? _readJoinStatus(SimulatedCommand command) {
    joinStatusPollCount += 1;
    if (joinStatusPollCount <= joinPollsBeforeAnswer) {
      final bool hasApproverRevealed =
          joinStatusPollCount > simulatedPollsBeforeReveal;
      return <String, Object?>{
        'state': 'waiting',
        'fingerprint_words': hasApproverRevealed
            ? simulatedWords
            : const <String>[],
      };
    }
    if (joinAnswer != 'approved') {
      return <String, Object?>{
        'state': joinAnswer,
        'fingerprint_words': simulatedWords,
      };
    }
    return <String, Object?>{
      'state': 'approved',
      'fingerprint_words': simulatedWords,
      ..._buildAccountJson(
        deviceName: joinedDeviceName!,
        role: joinedRole!,
        workspaceName: 'home',
        approvedBy: simulatedApproverId,
      ),
    };
  }

  Object? _createHostedAccount(SimulatedCommand command) {
    if (hasAccount) {
      throw const SimulatedNodeFailure('this device already has an account');
    }
    hasAccount = true;
    return _buildAccountJson(
      deviceName: command['device_name']! as String,
      role: command['role']! as String,
      workspaceName: command['workspace_name']! as String,
      approvedBy: null,
    );
  }

  Object? _readStatus(SimulatedCommand command) {
    return buildRunnerStatusJson(runnerLabels);
  }

  Map<String, Object?> _buildPairingScreen({
    required Map<String, Object?>? joining,
  }) {
    return <String, Object?>{
      'code': simulatedPairingCode,
      'display_code': simulatedDisplayCode,
      'server_address': simulatedServerAddress,
      'started_at': startedAt,
      'expires_at': expiresAt,
      'joining': joining,
    };
  }

  void _requirePairingCode(SimulatedCommand command) {
    if (command['code'] != simulatedPairingCode) {
      throw const SimulatedNodeFailure(
        'the pairing code does not match the session',
      );
    }
  }
}

const Map<String, Object?> _joiningJson = <String, Object?>{
  'name': 'joining-phone',
  'role': 'runner',
  'kind': 'phone',
  'key_kind': 'secure_enclave',
  'sealing_public_key': simulatedJoiningKey,
  'fingerprint_words': simulatedWords,
};

Map<String, Object?> _buildAccountJson({
  required String deviceName,
  required String role,
  required String workspaceName,
  required String? approvedBy,
}) {
  final Map<String, Object?> device = buildSimulatedDeviceJson(
    deviceId: 'account-device',
    name: deviceName,
    sealingPublicKey: simulatedJoiningKey,
    approvedBy: approvedBy,
  );
  return <String, Object?>{
    'device': <String, Object?>{...device, 'role': role},
    'workspaces': <Object?>[
      <String, Object?>{
        'id': 'workspace-of-$workspaceName',
        'name': workspaceName,
        'app_server_address': simulatedServerAddress,
        'protected_files': buildSimulatedProtectedFilesJson(
          defaultProtectedPatterns,
        ),
      },
    ],
  };
}
