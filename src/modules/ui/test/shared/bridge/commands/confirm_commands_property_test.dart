import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/unconfirmed_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/confirm_commands.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/simple_command_properties.dart';
import 'support/command_member_properties.dart';
import 'support/command_member_row.dart';
import 'support/modelled_command_properties.dart';

const int _fieldSeed = 7201200;
const int _fieldlessSeed = 7201300;
const int _replySeed = 7201400;
const int _mostItems = 4;

const List<ModelledCommandRow> _confirmFieldCommandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'confirm_item_command',
    commandName: 'confirm_item',
    build: _buildConfirmItem,
  ),
];

const List<CommandMemberRow> _confirmFieldlessCommandRows = <CommandMemberRow>[
  CommandMemberRow(
    typeName: 'list_unconfirmed_command',
    commandName: 'list_unconfirmed',
    construct: _constructListUnconfirmed,
  ),
];

CommandConstruction _constructListUnconfirmed(Random random) {
  return constructWithoutFields(const ListUnconfirmedCommand());
}

ModelledCommand _buildConfirmItem(Random random) {
  final UnconfirmedKind kind = pickOne(random, UnconfirmedKind.values);
  final String itemId = randomArgumentText(random);
  final String fingerprint = randomArgumentText(random);
  final ConfirmItemCommand command = ConfirmItemCommand(
    kind: kind,
    itemId: itemId,
    fingerprint: fingerprint,
  );
  return (
    command: command,
    givenFields: <Object?>[kind, itemId, fingerprint],
    keptFields: <Object?>[command.kind, command.itemId, command.fingerprint],
    expectedArguments: <String, Object?>{
      'kind': kind.wireName,
      'item_id': itemId,
      'fingerprint': fingerprint,
    },
  );
}

UnconfirmedItem _randomItem(Random random) {
  return UnconfirmedItem(
    kind: pickOne(random, UnconfirmedKind.values),
    itemId: randomArgumentText(random),
    name: randomArgumentText(random),
    isFinished: random.nextBool(),
    facts: <UnconfirmedFact>[
      for (int i = 0; i < random.nextInt(_mostItems); i += 1)
        UnconfirmedFact(
          label: randomArgumentText(random),
          text: randomArgumentText(random),
        ),
    ],
    fingerprint: randomArgumentText(random),
  );
}

void main() {
  testModelledCommandRows(_confirmFieldCommandRows, _fieldSeed);
  testFieldlessCommandRows(_confirmFieldlessCommandRows, _fieldlessSeed);

  test('test_list_unconfirmed_command_reply_property_keeps_every_item', () {
    final Random random = seededRandom(_replySeed);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Object?> sent = <Object?>[
        for (int j = 0; j < random.nextInt(_mostItems); j += 1)
          _randomItem(random).toJson(),
      ];

      final List<UnconfirmedItem> decoded = const ListUnconfirmedCommand()
          .decodeReply(sent);

      expect(<Object?>[
        for (final UnconfirmedItem item in decoded) item.toJson(),
      ], sent);
    }
  });
}
