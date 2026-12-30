import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/backup_request_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

import 'command_shape.dart';
import 'random_account_json.dart';
import 'random_typed_values.dart';

const List<CommandShape> backupRequestCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'request_server_backup',
    argumentFields: <String>{'device_id'},
    buildCommand: _buildRequestServerBackup,
    buildReplyJson: randomAppServersJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'withdraw_server_backup',
    argumentFields: <String>{'device_id'},
    buildCommand: _buildWithdrawServerBackup,
    buildReplyJson: randomAppServersJson,
    encodeReply: encodeValueReply,
  ),
];

NodeCommand<Object?> _buildRequestServerBackup(Random random) {
  return RequestServerBackupCommand(deviceId: randomDeviceId(random));
}

NodeCommand<Object?> _buildWithdrawServerBackup(Random random) {
  return WithdrawServerBackupCommand(deviceId: randomDeviceId(random));
}
