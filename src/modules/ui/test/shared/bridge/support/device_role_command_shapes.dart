import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';

import '../../../support/random_inputs.dart';
import 'command_shape.dart';
import 'random_typed_values.dart';

const List<CommandShape> deviceRoleCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'change_device_role',
    argumentFields: <String>{'device_id', 'role'},
    buildCommand: _buildChangeDeviceRole,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
];

NodeCommand<Object?> _buildChangeDeviceRole(Random random) {
  return ChangeDeviceRoleCommand(
    deviceId: randomDeviceId(random),
    role: pickOne(random, DeviceRole.values),
  );
}
