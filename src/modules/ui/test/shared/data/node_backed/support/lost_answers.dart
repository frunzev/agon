import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:flutter/foundation.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/scripted_node_transport.dart';
import 'node_command_names.dart';
import 'simulated_node_replies.dart';

final List<String> _passingFailures = <String>[
  encodeKindedErrorReply(
    message: simulatedOutageMessage,
    kind: serverUnreachableFailureKind,
  ),
  encodeErrorReply('the app server answered 421: it is a backup now'),
  encodeErrorReply('the app server answered 503: it is starting'),
];

final class LostAnswers {
  const LostAnswers({
    required this.random,
    required this.answer,
    required this.serverCommands,
    required this.isNextLost,
  });

  final Random random;
  final NodeAnswer answer;
  final Set<String> serverCommands;
  final ValueGetter<bool> isNextLost;

  String deliver(String inputJson) {
    final Object? commandName = readNodeCommandName(inputJson);
    if (serverCommands.contains(commandName) && isNextLost()) {
      return pickOne(random, _passingFailures);
    }
    return answer(inputJson);
  }
}
