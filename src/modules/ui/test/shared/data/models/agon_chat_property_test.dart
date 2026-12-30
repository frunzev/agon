import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/attached_file_samples.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_copies.dart';
import '../../bridge/support/random_run_json.dart';

const Set<RunStatus> _endedEarly = <RunStatus>{
  RunStatus.failed,
  RunStatus.cancelled,
};
const int _runCount = 4;
const Duration _instant = Duration(microseconds: 1);

List<ChatMessage> _randomMessages(Random random) {
  return <ChatMessage>[
    for (int i = 0; i < _runCount; i += 1)
      ...node.decodeRun(randomRunJson(random)).chat,
  ];
}

AgonChat _randomChat(Random random) {
  return AgonChat(
    messages: _randomMessages(random),
    turn: pickOne(random, AgonTurn.values),
  );
}

bool _isQuestion(ChatMessage message) => message.author == ChatAuthor.you;

Iterable<String> _listWordsAfter(
  ChatMessage question,
  List<ChatMessage> messages,
) {
  return messages
      .skip(messages.indexOf(question) + 1)
      .takeWhile((ChatMessage message) => !_isQuestion(message))
      .where((ChatMessage message) => message.author == ChatAuthor.agent)
      .map((ChatMessage message) => message.text);
}

ChatMessage _writeAgain(ChatMessage message) {
  return ChatMessage(
    at: message.at.add(_instant),
    author: message.author,
    text: message.text,
    isError: message.isError,
    waitingToSend: message.waitingToSend,
  );
}

void main() {
  test('test_find_agon_turn_property_only_a_done_run_answers', () {
    final Random random = seededRandom(10062);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = node.decodeRun(randomRunJson(random));
      final AgonTurn turn = findAgonTurn(
        status: run.status,
        messages: run.chat,
      );

      if (turn == AgonTurn.answered) {
        expect(run.status, RunStatus.done);
        expect(run.chat.last.author, isNot(ChatAuthor.you));
      }
      if (_endedEarly.contains(run.status)) {
        expect(turn, AgonTurn.stopped);
      }
    }
  });

  test('test_find_agon_turn_property_a_done_run_never_waits_on_silence', () {
    final Random random = seededRandom(10063);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = node.decodeRun(randomRunJson(random));
      final AgonChat silent = readTaskChat(
        copyRunWith(
          run,
          id: run.id,
          taskId: run.taskId,
          number: run.number,
          status: RunStatus.done,
          steps: run.steps,
          log: run.log,
          chat: const <ChatMessage>[],
        ),
      );
      final AgonChat waiting = readTaskChat(
        copyRunWith(
          run,
          id: run.id,
          taskId: run.taskId,
          number: run.number,
          status: RunStatus.running,
          steps: run.steps,
          log: run.log,
          chat: run.chat,
        ),
      );

      expect(silent.turn, AgonTurn.stopped);
      expect(waiting.turn, AgonTurn.working);
    }
  });

  test('test_read_task_chat_property_answers_are_what_the_agent_said', () {
    final Random random = seededRandom(10064);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = node.decodeRun(randomRunJson(random));

      final AgonChat chat = readTaskChat(run);

      final Iterable<ChatMessage> said = run.chat.where(
        (ChatMessage message) => message.author == ChatAuthor.agent,
      );
      expect(chat.messages, run.chat);
      expect(chat.problem, run.failure?.reason);
      expect(chat.answers, said.map((ChatMessage message) => message.text));
    }
  });

  test('test_exchanges_property_each_answer_stands_with_its_question', () {
    final Random random = seededRandom(2747006);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonChat chat = _randomChat(random);

      final List<AgonExchange> exchanges = chat.exchanges;

      expect(
        exchanges.map((AgonExchange exchange) => exchange.question),
        chat.messages.where(_isQuestion),
      );
      for (final (int position, AgonExchange exchange) in exchanges.indexed) {
        final bool isLast = position == exchanges.length - 1;
        expect(exchange.turn, isLast ? chat.turn : AgonTurn.answered);
        expect(
          exchange.answers,
          _listWordsAfter(exchange.question, chat.messages),
        );
      }
    }
  });

  test('test_find_exchange_property_a_message_is_known_once_it_was_read', () {
    final Random random = seededRandom(2747007);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonChat chat = _randomChat(random);

      for (final ChatMessage question in chat.messages.where(_isQuestion)) {
        final DateTime readAt = randomUtcMoment(random);
        final AgonExchange? found = chat.findExchange(
          question.withReadAt(readAt),
        );

        expect(found?.question, question);
        expect(chat.findExchange(_writeAgain(question)), isNull);
      }
    }
  });

  test('test_find_later_message_property_only_what_came_after_counts', () {
    final Random random = seededRandom(2747008);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonChat chat = _randomChat(random);
      final List<ChatMessage> messages = chat.messages;

      for (final (int position, ChatMessage earlier) in messages.indexed) {
        final List<ChatMessage> later = messages.sublist(position + 1);
        final String text = pickOne(random, messages).text;

        final ChatMessage? found = chat.findLaterMessage(text, after: earlier);

        final int foundPosition = later.indexWhere(
          (ChatMessage message) => message.text == text,
        );
        expect(found, foundPosition < 0 ? isNull : later[foundPosition]);
      }
    }
  });

  test('test_answers_property_a_picture_alone_is_no_answer', () {
    final Random random = seededRandom(10065);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String answer = 'Answer ${randomText(random)}';
      final List<AttachedFile> pictures = <AttachedFile>[
        AttachedFile(id: buildAttachedFileId(i), name: 'login.png'),
      ];
      final List<String> texts = <String>[
        answer,
        writeAttachedFiles(text: answer, files: pictures),
        writeAttachedFiles(text: '', files: pictures),
      ];

      final AgonChat chat = AgonChat(
        messages: <ChatMessage>[
          for (final String text in texts)
            ChatMessage(
              at: DateTime.utc(2026),
              author: ChatAuthor.agent,
              text: text,
              isError: false,
              waitingToSend: false,
            ),
        ],
        turn: AgonTurn.answered,
      );

      expect(chat.answers, texts.take(2));
    }
  });
}
