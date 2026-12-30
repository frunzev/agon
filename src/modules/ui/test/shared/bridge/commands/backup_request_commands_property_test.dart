import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/backup_request_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../support/hostile_texts.dart';
import '../support/random_account_json.dart';
import 'support/command_reply_properties.dart';
import 'support/modelled_command_properties.dart';

const List<String> _requiredReplyFields = <String>[
  'servers',
  'this_device',
  'can_keep_backup',
];

void main() {
  testModelledCommandRows(const <ModelledCommandRow>[
    ModelledCommandRow(
      typeName: 'request_server_backup_command',
      commandName: 'request_server_backup',
      build: _buildRequestServerBackup,
    ),
    ModelledCommandRow(
      typeName: 'withdraw_server_backup_command',
      commandName: 'withdraw_server_backup',
      build: _buildWithdrawServerBackup,
    ),
  ], 88100);
  testObjectReplyRows(const <ReplyRow>[
    ReplyRow(
      typeName: 'request_server_backup_command',
      commandName: 'request_server_backup',
      buildObjectJson: randomAppServersJson,
      requiredFields: _requiredReplyFields,
    ),
    ReplyRow(
      typeName: 'withdraw_server_backup_command',
      commandName: 'withdraw_server_backup',
      buildObjectJson: randomAppServersJson,
      requiredFields: _requiredReplyFields,
    ),
  ], 88150);
}

ModelledCommand _modelBackupCommand({
  required NodeCommand<Object?> command,
  required DeviceId givenDeviceId,
  required DeviceId keptDeviceId,
}) {
  return (
    command: command,
    givenFields: <Object?>[givenDeviceId],
    keptFields: <Object?>[keptDeviceId],
    expectedArguments: <String, Object?>{'device_id': givenDeviceId.value},
  );
}

ModelledCommand _buildRequestServerBackup(Random random) {
  final DeviceId deviceId = DeviceId(randomHostileText(random));
  final RequestServerBackupCommand command = RequestServerBackupCommand(
    deviceId: deviceId,
  );
  return _modelBackupCommand(
    command: command,
    givenDeviceId: deviceId,
    keptDeviceId: command.deviceId,
  );
}

ModelledCommand _buildWithdrawServerBackup(Random random) {
  final DeviceId deviceId = DeviceId(randomHostileText(random));
  final WithdrawServerBackupCommand command = WithdrawServerBackupCommand(
    deviceId: deviceId,
  );
  return _modelBackupCommand(
    command: command,
    givenDeviceId: deviceId,
    keptDeviceId: command.deviceId,
  );
}
