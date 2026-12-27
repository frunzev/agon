import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/run_values.dart' as node;
import 'package:agent_orchestration/data/models/agon_chat.dart';
import 'package:agent_orchestration/data/models/attached_file.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/rules/attached_files.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/random_run_json.dart';
import '../../support/attached_file_samples.dart';
import '../../support/random_inputs.dart';
import '../../support/run_copies.dart';

const Set<RunStatus> _endedEarly = <RunStatus>{
  RunStatus.failed,
  RunStatus.cancelled,
};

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
      expect(chat.answers, said.map((ChatMessage message) => message.text));
    }
  });

  test('test_latest_answered_message_property_stands_before_the_answer', () {
    final Random random = seededRandom(2747006);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ChatMessage> messages = node
          .decodeRun(randomRunJson(random))
          .chat;
      final AgonChat chat = AgonChat(
        messages: messages,
        turn: AgonTurn.answered,
      );

      final int answerPosition = messages.lastIndexWhere(
        (ChatMessage message) => message.author == ChatAuthor.agent,
      );
      final Iterable<ChatMessage> askedBefore = messages
          .take(max(0, answerPosition))
          .where((ChatMessage message) => message.author == ChatAuthor.you);

      expect(chat.latestAnsweredMessage, askedBefore.lastOrNull);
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
