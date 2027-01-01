import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter/foundation.dart';

import '../../../../support/fixed_clock.dart';
import 'pairing_reads_node.dart';
import 'simulated_node_replies.dart';
import 'simulated_runner_status.dart';

const String confirmJoinWordsCommand = 'confirm_join_words';
const String refuseJoinWordsCommand = 'refuse_join_words';
const String joinWordsStatusCommand = 'join_status';
const Duration joinWordsPollInterval = Duration(milliseconds: 1);
const Map<String, Object?> _savedJoin = <String, Object?>{
  'join_id': 'join-1',
  'display_code': '4F7K2-Q9XMD',
  'role': 'client',
};
const String _noPendingJoin = 'this device is not joining an account';

final class JoinWordsNode {
  JoinWordsNode({required this.words, required this.approvedStatus});

  final Map<String, Object?> approvedStatus;
  final List<String> commandNames = <String>[];
  final List<List<Object?>> confirmedWords = <List<Object?>>[];
  List<String> words;
  bool isApprovedByServer = true;
  bool hasPendingJoin = false;
  bool hasAccount = false;

  late final NodeCommandChannel channel = buildSimulatedChannel(answer);

  String answer(String inputJson) {
    final Map<String, Object?> command =
        jsonDecode(inputJson) as Map<String, Object?>;
    final String commandName = command['command']! as String;
    commandNames.add(commandName);
    return answerSimulatedCommand(
      inputJson: inputJson,
      handlers: <String, SimulatedHandler>{
        'join_with_code': _joinWithCode,
        joinWordsStatusCommand: _readStatus,
        confirmJoinWordsCommand: _confirmWords,
        refuseJoinWordsCommand: _refuseWords,
        'list_devices': (SimulatedCommand _) => const <Object?>[],
        'status': (SimulatedCommand _) => <String, Object?>{
          ...buildRunnerStatusJson(const <String>[]),
          'pending_join': hasPendingJoin ? _savedJoin : null,
        },
      },
      failingCommands: const <String>{},
    );
  }

  Object? _joinWithCode(SimulatedCommand command) {
    hasPendingJoin = true;
    return <String, Object?>{
      'join_id': 'join-1',
      'display_code': command['code'],
    };
  }

  Object? _readStatus(SimulatedCommand command) {
    if (!hasPendingJoin) {
      throw const SimulatedNodeFailure(_noPendingJoin);
    }
    final bool isConfirmed = confirmedWords.any(
      (List<Object?> confirmed) => listEquals(confirmed, words),
    );
    if (!isApprovedByServer || !isConfirmed) {
      return <String, Object?>{'state': 'waiting', 'fingerprint_words': words};
    }
    hasPendingJoin = false;
    hasAccount = true;
    return approvedStatus;
  }

  Object? _confirmWords(SimulatedCommand command) {
    confirmedWords.add(command['fingerprint_words']! as List<Object?>);
    return null;
  }

  Object? _refuseWords(SimulatedCommand command) {
    hasPendingJoin = false;
    return null;
  }
}

JoinWordsNode buildJoinWordsNode(
  Random random, {
  required List<String> words,
}) {
  return JoinWordsNode(
    words: words,
    approvedStatus: buildApprovedStatusJson(random, approverId: null),
  );
}

NodeBackedPairingRepository buildJoinWordsRepository(JoinWordsNode node) {
  return NodeBackedPairingRepository(
    channel: node.channel,
    clock: FixedClock(DateTime.utc(2026, 10, 31, 12)),
    pollInterval: joinWordsPollInterval,
  );
}
