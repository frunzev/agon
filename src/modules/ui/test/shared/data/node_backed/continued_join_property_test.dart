import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_join_words.dart';
import 'support/join_words_node.dart';
import 'support/pairing_repository_harness.dart';
import 'support/simulated_pairing_node.dart';

const int _iterations = 10;

JoinWordsNode _buildNode(Random random, {required bool hasSavedJoin}) {
  final JoinWordsNode node = buildJoinWordsNode(
    random,
    words: randomJoinWords(random),
  );
  node.hasPendingJoin = hasSavedJoin;
  return node;
}

Future<void> _confirmShownWords(NodeBackedPairingRepository repository) async {
  await waitUntil(() => repository.findWaitingJoin() != null);
  repository.answerJoinWords(JoinWordsAnswer.match);
}

void main() {
  test('test_continue_saved_join_property_it_ends_with_the_account', () async {
    final Random random = seededRandom(20270114);
    for (int i = 0; i < _iterations; i += 1) {
      final JoinWordsNode node = _buildNode(random, hasSavedJoin: true);
      final NodeBackedPairingRepository repository = buildJoinWordsRepository(
        node,
      );

      final Future<PairingOutcome?> continuing = repository
          .continueSavedJoin();
      await _confirmShownWords(repository);
      final PairingOutcome? outcome = await continuing;

      expect(outcome, isNotNull);
      expect(node.hasAccount, isTrue);
      expect(node.commandNames, isNot(contains('join_with_code')));
      expect(repository.findWaitingJoin(), isNull);
      repository.dispose();
    }
  });

  test('test_continue_saved_join_property_without_one_it_asks_nothing_'
      'more', () async {
    final Random random = seededRandom(20270115);
    for (int i = 0; i < _iterations; i += 1) {
      final JoinWordsNode node = _buildNode(random, hasSavedJoin: false);
      final NodeBackedPairingRepository repository = buildJoinWordsRepository(
        node,
      );

      final PairingOutcome? outcome = await repository.continueSavedJoin();

      expect(outcome, isNull);
      expect(node.commandNames, <String>['status']);
      repository.dispose();
    }
  });

  test('test_join_with_code_property_a_new_code_ends_the_continued_'
      'join', () async {
    final Random random = seededRandom(20270116);
    for (int i = 0; i < _iterations; i += 1) {
      final JoinWordsNode node = _buildNode(random, hasSavedJoin: true);
      node.isApprovedByServer = false;
      final NodeBackedPairingRepository repository = buildJoinWordsRepository(
        node,
      );
      final Future<PairingOutcome?> continuing = repository
          .continueSavedJoin();
      if (random.nextBool()) {
        await waitUntil(() => repository.findWaitingJoin() != null);
      }

      final Future<PairingOutcome> joining = repository.joinWithCode(
        serverAddress: null,
        code: simulatedDisplayCode,
        deviceName: 'joining-phone',
        role: pickOne(random, DeviceRole.values),
      );
      final PairingOutcome? continued = await continuing;
      node.isApprovedByServer = true;
      await _confirmShownWords(repository);
      await joining;

      expect(continued, isNull);
      expect(node.hasAccount, isTrue);
      expect(repository.findWaitingJoin(), isNull);
      repository.dispose();
    }
  });
}
