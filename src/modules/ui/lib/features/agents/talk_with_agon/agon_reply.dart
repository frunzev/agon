import 'dart:convert';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_answers.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';

final RegExp _actionBlock = RegExp(
  r'```agon[ \t]*\n(.*?)\n?```',
  dotAll: true,
);

String readAgonSpeech(String reply) {
  final String withoutActions = reply.replaceAll(_actionBlock, '');
  return withoutActions.replaceAll(answersBlock, '').trim();
}

List<AgonAction> readAgonActions(String reply) {
  final List<AgonAction> actions = <AgonAction>[];
  for (final RegExpMatch block in _actionBlock.allMatches(reply)) {
    final Object? listed = jsonDecode(block.group(1)!);
    if (listed is! List<Object?>) {
      throw const FormatException('the block must hold a JSON list');
    }
    actions.addAll(listed.map(_readAction));
  }
  return actions;
}

AgonAction _readAction(Object? json) {
  final JsonObject fields = decodeObject(json);
  return AgonAction(
    name: readField(fields, commandNameField, decodeText),
    arguments: <String, Object?>{
      for (final MapEntry<String, Object?> field in fields.entries)
        if (field.key != commandNameField) field.key: field.value,
    },
  );
}
