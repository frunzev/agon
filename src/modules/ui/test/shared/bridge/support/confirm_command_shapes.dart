import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/unconfirmed_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/confirm_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';

import '../../../support/random_inputs.dart';
import 'command_shape.dart';
import 'node_json_primitives.dart';
import 'random_unconfirmed_json.dart';

const int _largestItemCount = 4;

const List<CommandShape> confirmCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'list_unconfirmed',
    argumentFields: <String>{},
    buildCommand: _buildListUnconfirmed,
    buildReplyJson: _randomItemsJson,
    encodeReply: encodeListReply,
  ),
  CommandShape(
    commandName: 'confirm_item',
    argumentFields: <String>{'kind', 'item_id', 'fingerprint'},
    buildCommand: _buildConfirmItem,
    buildReplyJson: buildNoReply,
    encodeReply: encodeNoReply,
  ),
];

NodeCommand<Object?> _buildListUnconfirmed(Random random) {
  return const ListUnconfirmedCommand();
}

NodeCommand<Object?> _buildConfirmItem(Random random) {
  return ConfirmItemCommand(
    kind: pickOne(random, UnconfirmedKind.values),
    itemId: randomUuidText(random),
    fingerprint: randomText(random),
  );
}

Object? _randomItemsJson(Random random) {
  return randomUnconfirmedJson(
    random,
    count: random.nextInt(_largestItemCount),
  );
}
