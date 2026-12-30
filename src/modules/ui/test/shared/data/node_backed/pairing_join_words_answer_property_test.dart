import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_join_words.dart';
import 'support/join_words_node.dart';
import 'support/pairing_repository_harness.dart';
import 'support/simulated_pairing_node.dart';

const int _iterations = 10;
const int _mostExtraPolls = 5;

typedef _WordsRig = ({
  JoinWordsNode node,
  NodeBackedPairingRepository repository,
  Future<PairingOutcome> joining,
});

Future<_WordsRig> _joinUntilWordsShow(Random random) async {
  final JoinWordsNode node = buildJoinWordsNode(
    random,
    words: randomJoinWords(random),
  );
  node.isApprovedByServer = random.nextBool();
  final NodeBackedPairingRepository repository = buildJoinWordsRepository(
    node,
  );
  final Future<PairingOutcome> joining = repository.joinWithCode(
    serverAddress: null,
    code: simulatedDisplayCode,
    deviceName: 'joining-phone',
    role: pickOne(random, DeviceRole.values),
  );
  await waitUntil(() => repository.findWaitingJoin() != null);
  return (node: node, repository: repository, joining: joining);
}

Future<void> _waitForStatusPolls(JoinWordsNode node, int polls) async {
  final int target = _countPolls(node) + polls;
  await waitUntil(() => _countPolls(node) >= target);
}

int _countPolls(JoinWordsNode node) {
  return node.commandNames
      .where((String name) => name == joinWordsStatusCommand)
      .length;
}

void main() {
  test('test_answer_join_words_property_no_answer_never_joins', () async {
    final Random random = seededRandom(98101);
    for (int i = 0; i < _iterations; i += 1) {
      final _WordsRig rig = await _joinUntilWordsShow(random);
      rig.node.isApprovedByServer = true;

      await _waitForStatusPolls(rig.node, 1 + random.nextInt(_mostExtraPolls));

      expect(rig.node.hasAccount, isFalse);
      expect(rig.node.confirmedWords, isEmpty);
      expect(rig.node.commandNames, isNot(contains(refuseJoinWordsCommand)));
      expect(rig.repository.findWaitingJoin()?.wordsAnswer, isNull);
      rig.repository.answerJoinWords(JoinWordsAnswer.differ);
      await expectLater(rig.joining, throwsA(isA<PeopleFacingRefusal>()));
      rig.repository.dispose();
    }
  });

  test('test_answer_join_words_property_a_match_confirms_the_shown_words_'
      'and_joins', () async {
    final Random random = seededRandom(98102);
    for (int i = 0; i < _iterations; i += 1) {
      final _WordsRig rig = await _joinUntilWordsShow(random);
      final List<String> shownWords = rig.repository
          .findWaitingJoin()!
          .fingerprintWords;

      rig.repository.answerJoinWords(JoinWordsAnswer.match);
      expect(
        rig.repository.findWaitingJoin()?.wordsAnswer,
        JoinWordsAnswer.match,
      );
      await _waitForStatusPolls(rig.node, 1);
      rig.node.isApprovedByServer = true;
      await rig.joining;

      expect(rig.node.hasAccount, isTrue);
      expect(rig.node.confirmedWords, isNotEmpty);
      expect(rig.node.confirmedWords, everyElement(shownWords));
      expect(rig.repository.findWaitingJoin(), isNull);
      rig.repository.dispose();
    }
  });

  test('test_answer_join_words_property_a_difference_ends_the_join_'
      'without_an_account', () async {
    final Random random = seededRandom(98103);
    for (int i = 0; i < _iterations; i += 1) {
      final _WordsRig rig = await _joinUntilWordsShow(random);

      rig.repository.answerJoinWords(JoinWordsAnswer.differ);
      await expectLater(rig.joining, throwsA(isA<PeopleFacingRefusal>()));
      final int commandsAtTheEnd = rig.node.commandNames.length;
      await Future<void>.delayed(joinWordsPollInterval * _mostExtraPolls);

      expect(rig.node.commandNames.last, refuseJoinWordsCommand);
      expect(rig.node.commandNames, hasLength(commandsAtTheEnd));
      expect(rig.node.confirmedWords, isEmpty);
      expect(rig.node.hasPendingJoin, isFalse);
      expect(rig.node.hasAccount, isFalse);
      expect(rig.repository.findWaitingJoin(), isNull);
      rig.repository.dispose();
    }
  });

  test('test_answer_join_words_property_words_swapped_after_showing_are_'
      'never_confirmed', () async {
    final Random random = seededRandom(98104);
    for (int i = 0; i < _iterations; i += 1) {
      final _WordsRig rig = await _joinUntilWordsShow(random);
      final List<String> shownWords = rig.node.words;
      rig.node.words = randomJoinWords(random);
      rig.node.isApprovedByServer = true;
      await _waitForStatusPolls(rig.node, 1);

      rig.repository.answerJoinWords(JoinWordsAnswer.match);
      await _waitForStatusPolls(rig.node, 2);

      expect(rig.node.confirmedWords, everyElement(shownWords));
      expect(rig.node.hasAccount, isFalse);
      rig.repository.answerJoinWords(JoinWordsAnswer.differ);
      await expectLater(rig.joining, throwsA(isA<PeopleFacingRefusal>()));
      rig.repository.dispose();
    }
  });

  test('test_answer_join_words_property_no_shown_words_means_no_answer', () {
    final Random random = seededRandom(98105);
    for (int i = 0; i < _iterations; i += 1) {
      final JoinWordsNode node = buildJoinWordsNode(
        random,
        words: randomJoinWords(random),
      );
      final NodeBackedPairingRepository repository = buildJoinWordsRepository(
        node,
      );

      expect(
        () => repository.answerJoinWords(
          pickOne(random, JoinWordsAnswer.values),
        ),
        throwsA(
          isA<PeopleFacingRefusal>().having(
            (PeopleFacingRefusal refusal) => refusal.message,
            'message',
            noWordsToCompare,
          ),
        ),
      );
      expect(node.commandNames, isEmpty);
      repository.dispose();
    }
  });
}
