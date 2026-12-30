import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/commands/pairing_commands.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_join_words.dart';
import 'command_shape.dart';
import 'random_account_json.dart';
import 'random_typed_values.dart';

const List<CommandShape> pairingCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'start_pairing',
    argumentFields: <String>{},
    buildCommand: _buildStartPairing,
    buildReplyJson: randomPairingRequestScreenJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'pairing_request',
    argumentFields: <String>{'code'},
    buildCommand: _buildPairingRequest,
    buildReplyJson: randomPairingRequestScreenJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'approve_pairing',
    argumentFields: <String>{'code', 'workspace_ids'},
    buildCommand: _buildApprovePairing,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'reject_pairing',
    argumentFields: <String>{'code'},
    buildCommand: _buildRejectPairing,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'cancel_pairing',
    argumentFields: <String>{'code'},
    buildCommand: _buildCancelPairing,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'join_with_code',
    argumentFields: <String>{'server_address', 'code', 'device_name', 'role'},
    buildCommand: _buildJoinWithCode,
    buildReplyJson: randomPendingJoinJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'confirm_join_words',
    argumentFields: <String>{'fingerprint_words'},
    buildCommand: _buildConfirmJoinWords,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'refuse_join_words',
    argumentFields: <String>{},
    buildCommand: _buildRefuseJoinWords,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
  CommandShape(
    commandName: 'join_status',
    argumentFields: <String>{},
    buildCommand: _buildJoinStatus,
    buildReplyJson: randomJoinStatusJson,
    encodeReply: encodeValueReply,
  ),
];

NodeCommand<Object?> _buildStartPairing(Random random) {
  return const StartPairingCommand();
}

NodeCommand<Object?> _buildPairingRequest(Random random) {
  return PairingRequestCommand(code: randomText(random));
}

NodeCommand<Object?> _buildApprovePairing(Random random) {
  return ApprovePairingCommand(
    code: randomText(random),
    workspaceIds: randomWorkspaceIds(random),
  );
}

NodeCommand<Object?> _buildRejectPairing(Random random) {
  return RejectPairingCommand(code: randomText(random));
}

NodeCommand<Object?> _buildCancelPairing(Random random) {
  return CancelPairingCommand(code: randomText(random));
}

NodeCommand<Object?> _buildJoinWithCode(Random random) {
  return JoinWithCodeCommand(
    serverAddress: unreachableServerAddress,
    code: randomText(random),
    deviceName: randomText(random),
    role: pickOne(random, DeviceRole.values),
  );
}

NodeCommand<Object?> _buildConfirmJoinWords(Random random) {
  return ConfirmJoinWordsCommand(fingerprintWords: randomJoinWords(random));
}

NodeCommand<Object?> _buildRefuseJoinWords(Random random) {
  return const RefuseJoinWordsCommand();
}

NodeCommand<Object?> _buildJoinStatus(Random random) {
  return const JoinStatusCommand();
}
