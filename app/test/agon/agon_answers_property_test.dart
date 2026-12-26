import 'dart:math';

import 'package:agent_orchestration/agon/agon_answers.dart';
import 'package:agent_orchestration/agon/agon_reply.dart';
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import '../support/scripted_agon.dart';

const int _mostAnswers = 4;

List<String> _randomAnswers(Random random) {
  return <String>[
    for (int i = 0; i <= random.nextInt(_mostAnswers); i += 1)
      'answer $i ${randomWordPhrase(random)}'.trim(),
  ];
}

ChatMessage _write(ChatAuthor author, String text) {
  return ChatMessage(
    at: DateTime.utc(2026),
    author: author,
    text: text,
    isError: false,
    waitingToSend: false,
  );
}

void main() {
  test('test_read_offered_answers_property_reads_back_every_answer', () {
    final Random random = seededRandom(90121);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String question = randomWordPhrase(random).trim();
      final List<String> answers = _randomAnswers(random);
      final String reply = writeAgonQuestion(question, answers);

      expect(readOfferedAnswers(reply), answers);
      expect(readAgonSpeech(reply), question);
      expect(readAgonActions(reply), isEmpty);
      expect(readOfferedAnswers(question), isEmpty);
    }
  });

  test('test_list_open_answers_property_only_for_the_newest_question', () {
    final Random random = seededRandom(90122);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> answers = _randomAnswers(random);
      final AgonTurn turn = pickOne(random, AgonTurn.values);
      final bool isAnswered = random.nextBool();
      final AgonChat chat = AgonChat(
        turn: turn,
        messages: <ChatMessage>[
          _write(ChatAuthor.agent, writeAgonQuestion('Which?', answers)),
          if (isAnswered) _write(ChatAuthor.you, answers.first),
        ],
      );

      final bool isOpen = turn == AgonTurn.answered && !isAnswered;
      expect(listOpenAnswers(chat), isOpen ? answers : isEmpty);
      expect(listOpenAnswers(null), isEmpty);
    }
  });
}
