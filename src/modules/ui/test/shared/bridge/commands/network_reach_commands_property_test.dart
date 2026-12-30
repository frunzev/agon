import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/network_reach_commands.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/hostile_texts.dart';
import '../support/node_wire_names.dart';
import 'support/command_member_properties.dart';
import 'support/command_member_row.dart';
import 'support/modelled_command_properties.dart';

const int _firstMemberSeed = 7368000;
const int _fieldlessSeed = 7368700;
const int _replySeed = 7368500;
const int _strangeReplySeed = 7368600;

const List<CommandMemberRow> _fieldlessCommandRows = <CommandMemberRow>[
  CommandMemberRow(
    typeName: 'network_reach_command',
    commandName: 'network_reach',
    construct: _constructNetworkReach,
  ),
];

const List<ModelledCommandRow> _networkReachCommandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'choose_network_reach_command',
    commandName: 'choose_network_reach',
    build: _buildChooseNetworkReach,
  ),
];

void main() {
  testFieldlessCommandRows(_fieldlessCommandRows, _fieldlessSeed);
  testModelledCommandRows(_networkReachCommandRows, _firstMemberSeed);

  test('test_network_reach_command_decode_reply_property_reads_both', () {
    final Random random = seededRandom(_replySeed);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String wireName = pickOne(random, nodeNetworkReaches);

      final NetworkReach reach = const NetworkReachCommand().decodeReply(
        wireName,
      );

      expect(reach.wireName, wireName);
    }
  });

  test('test_network_reach_command_decode_reply_property_refuses_others', () {
    final Random random = seededRandom(_strangeReplySeed);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Object? strangeReply = pickOne<Object?>(random, <Object?>[
        null,
        random.nextBool(),
        random.nextInt(2),
        randomHostileText(random),
      ]);

      expect(
        () => const NetworkReachCommand().decodeReply(strangeReply),
        throwsFormatException,
      );
    }
  });
}

CommandConstruction _constructNetworkReach(Random random) {
  return constructWithoutFields(const NetworkReachCommand());
}

ModelledCommand _buildChooseNetworkReach(Random random) {
  final NetworkReach reach = pickOne(random, NetworkReach.values);
  final ChooseNetworkReachCommand command = ChooseNetworkReachCommand(
    reach: reach,
  );
  return (
    command: command,
    givenFields: <Object?>[reach],
    keptFields: <Object?>[command.reach],
    expectedArguments: <String, Object?>{'reach': reach.wireName},
  );
}
