import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/fingerprint_words.dart';
import 'package:agent_orchestration/features/devices/pair_device/join_words_panel.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_join_words.dart';
import 'pairing_code_entry_probe.dart';

final class _WaitingProbe {
  _WaitingProbe({
    required this.probe,
    required this.typedCode,
    required this.words,
  });

  final PairingCodeEntryProbe probe;
  final String typedCode;
  final List<String> words;
}

Future<_WaitingProbe> _joinUntilWordsShow(
  WidgetTester tester,
  Random random,
) async {
  final PairingCodeEntryProbe probe = randomPairingCodeEntryProbe(random);
  final String typedCode = randomValidPairingCode(random);
  final List<String> words = randomJoinWords(random);
  probe.repository.pendingJoin = Completer<void>();
  await pumpPairingCodeEntry(tester, random, probe);
  await enterFieldText(tester, label: pairingCodeLabel, text: typedCode);
  await tapVisible(tester, find.text(probe.pairLabel));
  await tester.pump();
  probe.repository.showWaitingJoin(
    WaitingJoin(code: typedCode, fingerprintWords: words, wordsAnswer: null),
  );
  await tester.pump();
  return _WaitingProbe(probe: probe, typedCode: typedCode, words: words);
}

Future<void> _answer(WidgetTester tester, String label) async {
  await tapVisible(tester, find.text(label));
  await tester.pump();
}

void main() {
  testWidgets('test_join_words_panel_property_asks_before_joining', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(98201);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _WaitingProbe waiting = await _joinUntilWordsShow(tester, random);

      final FingerprintWords shown = tester.widget<FingerprintWords>(
        find.byType(FingerprintWords),
      );
      expect(tester.takeException(), isNull);
      expect(shown.words, waiting.words);
      expect(find.text(wordsQuestionTitle), findsOneWidget);
      expect(find.text(wordsMatchLabel), findsOneWidget);
      expect(find.text(wordsDifferLabel), findsOneWidget);
      expect(findPairingButton(waiting.probe.pairLabel), findsNothing);
      expect(waiting.probe.repository.wordsAnswers, isEmpty);
      expect(
        waiting.probe.navigation.currentRoute,
        isA<PairingCodeEntryRoute>(),
      );
    }
  });

  testWidgets('test_join_words_panel_property_a_match_can_still_be_taken_'
      'back', (WidgetTester tester) async {
    final Random random = seededRandom(98202);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _WaitingProbe waiting = await _joinUntilWordsShow(tester, random);

      await _answer(tester, wordsMatchLabel);
      final List<JoinWordsAnswer> afterMatch = List<JoinWordsAnswer>.of(
        waiting.probe.repository.wordsAnswers,
      );
      expect(find.text(wordsMatchLabel), findsNothing);
      await _answer(tester, wordsDifferLabel);

      expect(afterMatch, <JoinWordsAnswer>[JoinWordsAnswer.match]);
      expect(waiting.probe.repository.wordsAnswers, <JoinWordsAnswer>[
        JoinWordsAnswer.match,
        JoinWordsAnswer.differ,
      ]);
    }
  });

  testWidgets('test_join_words_panel_property_a_difference_offers_nothing_'
      'more', (WidgetTester tester) async {
    final Random random = seededRandom(98203);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _WaitingProbe waiting = await _joinUntilWordsShow(tester, random);

      await _answer(tester, wordsDifferLabel);

      expect(waiting.probe.repository.wordsAnswers, <JoinWordsAnswer>[
        JoinWordsAnswer.differ,
      ]);
      expect(find.text(wordsMatchLabel), findsNothing);
      expect(find.text(wordsDifferLabel), findsNothing);
    }
  });

  testWidgets('test_join_words_panel_property_a_stopped_join_returns_to_the_'
      'code', (WidgetTester tester) async {
    final Random random = seededRandom(98204);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _WaitingProbe waiting = await _joinUntilWordsShow(tester, random);
      final PairingCodeEntryProbe probe = waiting.probe;
      final String explanation = 'stopped ${randomJoinWords(random).first}';
      await _answer(tester, wordsDifferLabel);

      probe.repository.joinRefusal.problem = PeopleFacingRefusal(explanation);
      probe.repository.pendingJoin!.complete();
      probe.repository.showWaitingJoin(null);
      await tester.pump();
      await tester.pump();

      expect(find.text(explanation), findsOneWidget);
      expect(find.text(wordsQuestionTitle), findsNothing);
      expect(
        findFieldText(pairingCodeLabel, waiting.typedCode),
        findsOneWidget,
      );
      expect(probe.navigation.currentRoute, isA<PairingCodeEntryRoute>());
    }
  });
}
