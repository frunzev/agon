import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/computer_permission_commands.dart';
import 'package:agent_orchestration/shared/data/models/computer_permission.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/hostile_texts.dart';
import 'support/modelled_command_properties.dart';

const int _firstMemberSeed = 7369000;
const int _replySeed = 7369500;

const List<ModelledCommandRow> _rows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'computer_permission_command',
    commandName: 'computer_permission',
    build: _buildComputerPermission,
  ),
  ModelledCommandRow(
    typeName: 'choose_computer_permission_command',
    commandName: 'choose_computer_permission',
    build: _buildChooseComputerPermission,
  ),
];

void main() {
  testModelledCommandRows(_rows, _firstMemberSeed);

  test('test_computer_permission_command_decode_reply_property_reads_only_'
      'flags', () {
    final Random random = seededRandom(_replySeed);
    for (int i = 0; i < propertyIterations; i += 1) {
      final ComputerPermissionCommand command = ComputerPermissionCommand(
        permission: pickOne(random, ComputerPermission.values),
      );
      final bool isAllowed = random.nextBool();
      final Object? strangeReply = pickOne<Object?>(random, <Object?>[
        null,
        random.nextInt(2),
        randomHostileText(random),
      ]);

      expect(command.decodeReply(isAllowed), isAllowed);
      expect(() => command.decodeReply(strangeReply), throwsFormatException);
    }
  });
}

ModelledCommand _buildComputerPermission(Random random) {
  final ComputerPermission permission = pickOne(
    random,
    ComputerPermission.values,
  );
  final ComputerPermissionCommand command = ComputerPermissionCommand(
    permission: permission,
  );
  return (
    command: command,
    givenFields: <Object?>[permission],
    keptFields: <Object?>[command.permission],
    expectedArguments: <String, Object?>{'permission': permission.wireName},
  );
}

ModelledCommand _buildChooseComputerPermission(Random random) {
  final ComputerPermission permission = pickOne(
    random,
    ComputerPermission.values,
  );
  final bool isAllowed = random.nextBool();
  final ChooseComputerPermissionCommand command =
      ChooseComputerPermissionCommand(
        permission: permission,
        isAllowed: isAllowed,
      );
  return (
    command: command,
    givenFields: <Object?>[permission, isAllowed],
    keptFields: <Object?>[command.permission, command.isAllowed],
    expectedArguments: <String, Object?>{
      'permission': permission.wireName,
      'allowed': isAllowed,
    },
  );
}
