import 'dart:math';

import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fixed_clock.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_join_words.dart';
import '../../desktop/support/time_passing.dart';
import 'support/join_words_node.dart';
import 'support/lost_answers.dart';
import 'support/pairing_repository_harness.dart';
import 'support/simulated_node_replies.dart';
import 'support/simulated_pairing_node.dart';

const int _iterations = 10;
const int _mostWaits = 4;
const int _longestOutageSeconds = 10;
const Set<String> _serverQuestions = <String>{
  joinWordsStatusCommand,
  'list_devices',
  'status',
};
const Map<String, String> _endByAnswer = <String, String>{
  'approved': simulatedApproverName,
  'rejected': 'The other device rejected this pairing',
  'expired': 'The pairing code expired before it was approved',
};

NodeBackedPairingRepository _openRepository(LostAnswers lostAnswers) {
  return NodeBackedPairingRepository(
    channel: buildSimulatedChannel(lostAnswers.deliver),
    clock: FixedClock(pairingStart),
    pollInterval: joinWordsPollInterval,
  );
}

Future<String?> _joinAndDescribeTheEnd(PairingRepository repository) async {
  try {
    final PairingOutcome outcome = await repository.joinWithCode(
      serverAddress: null,
      code: simulatedDisplayCode,
      deviceName: 'joining-phone',
      role: DeviceRole.client,
    );
    return outcome.approverName;
  } on Object catch (problem) {
    if (problem is! PeopleFacingRefusal) {
      rethrow;
    }
    return problem.message;
  }
}

Duration _randomOutage(Random random) {
  return Duration(seconds: random.nextInt(_longestOutageSeconds));
}

void main() {
  testWidgets('test_wait_for_join_answer_property_lost_answers_only_delay_'
      'the_end', (WidgetTester tester) async {
    final Random random = seededRandom(90701);
    for (int i = 0; i < _iterations; i += 1) {
      final String joinAnswer = pickOne(random, _endByAnswer.keys.toList());
      final SimulatedPairingNode simulated = buildPairingNode(
        joinPollsBeforeAnswer: random.nextInt(_mostWaits),
        joinAnswer: joinAnswer,
      );
      final NodeBackedPairingRepository repository = _openRepository(
        LostAnswers(
          random: random,
          answer: simulated.answer,
          serverCommands: _serverQuestions,
          isNextLost: random.nextBool,
        ),
      );

      final Future<String?> joinEnd = _joinAndDescribeTheEnd(repository);
      await pumpUntilOver(tester, joinEnd);

      expect(await joinEnd, _endByAnswer[joinAnswer]);
      expect(simulated.joinServerAddresses, hasLength(1));
      repository.dispose();
    }
  });

  testWidgets('test_answer_join_words_property_the_people_decide_during_an_'
      'outage_too', (WidgetTester tester) async {
    final Random random = seededRandom(90702);
    for (int i = 0; i < _iterations; i += 1) {
      final JoinWordsNode simulated = buildJoinWordsNode(
        random,
        words: randomJoinWords(random),
      );
      simulated.isApprovedByServer = false;
      bool isServerSilent = false;
      final NodeBackedPairingRepository repository = _openRepository(
        LostAnswers(
          random: random,
          answer: simulated.answer,
          serverCommands: _serverQuestions,
          isNextLost: () => isServerSilent,
        ),
      );
      final Future<String?> joinEnd = _joinAndDescribeTheEnd(repository);
      final Future<void> showingWords = waitUntil(
        () => repository.findWaitingJoin() != null,
      );
      await pumpUntilOver(tester, showingWords);

      isServerSilent = true;
      await tester.pump(_randomOutage(random));
      final JoinWordsAnswer answer = pickOne(random, JoinWordsAnswer.values);
      repository.answerJoinWords(answer);
      simulated.isApprovedByServer = true;
      await tester.pump(_randomOutage(random));
      isServerSilent = answer == JoinWordsAnswer.differ;
      await pumpUntilOver(tester, joinEnd);

      expect(simulated.hasAccount, answer == JoinWordsAnswer.match);
      expect(simulated.hasPendingJoin, isFalse);
      repository.dispose();
    }
  });
}
