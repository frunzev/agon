import 'dart:math';

import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/agent_conversation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../models/support/random_run_records.dart';
import '../models/support/random_runs.dart';

const int _largestReadCount = 6;

ChatMessage _randomMessage(Random random) {
  final ChatMessage message = randomChatMessage(random);
  if (random.nextInt(4) == 0) {
    return message.withReadAt(randomUtcMoment(random));
  }
  return message;
}

List<ChatMessage> _randomChat(Random random) {
  return <ChatMessage>[
    ...randomRecordsOf(random, _randomMessage),
    ...randomRecordsOf(random, _randomMessage),
  ];
}

void main() {
  test('test_mark_messages_read_property_marks_only_the_first_unread', () {
    final Random random = seededRandom(88051);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<ChatMessage> chat = _randomChat(random);
      final int readCount = random.nextInt(_largestReadCount);
      final DateTime at = randomUtcMoment(random);

      final List<ChatMessage> marked = markMessagesRead(
        chat: chat,
        readCount: readCount,
        at: at,
      );

      expect(marked, hasLength(chat.length));
      int ownMessageCount = 0;
      for (int index = 0; index < chat.length; index += 1) {
        final ChatMessage before = chat[index];
        final ChatMessage after = marked[index];
        final bool isOwn = before.author == ChatAuthor.you;
        ownMessageCount += isOwn ? 1 : 0;
        final bool isRead = isOwn && ownMessageCount <= readCount;

        if (isRead && before.readAt == null) {
          expect(after.readAt, at);
          expect(after.text, before.text);
          expect(after.at, before.at);
          expect(after.author, before.author);
        } else {
          expect(after, same(before));
        }
      }
    }
  });

  test('test_mark_messages_read_property_marking_twice_changes_nothing', () {
    final Random random = seededRandom(88052);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int readCount = random.nextInt(_largestReadCount);
      final List<ChatMessage> marked = markMessagesRead(
        chat: _randomChat(random),
        readCount: readCount,
        at: randomUtcMoment(random),
      );

      final List<ChatMessage> markedAgain = markMessagesRead(
        chat: marked,
        readCount: readCount,
        at: randomUtcMoment(random),
      );

      expect(markedAgain, marked);
    }
  });

  test('test_list_slash_commands_property_changes_only_the_named_step', () {
    final Random random = seededRandom(88053);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RunStep> steps = <RunStep>[
        randomRunStep(random),
        ...randomRecordsOf(random, randomRunStep),
      ];
      final Run run = buildRandomRun(
        random,
        number: 1,
        status: pickOne(random, RunStatus.values),
        steps: steps,
        log: randomRecordsOf(random, randomLogLine),
        chat: _randomChat(random),
      );
      final String stepName = pickOne(random, steps).name;
      final List<String> commands = randomRecordsOf(random, randomText);

      final Run changed = listSlashCommands(
        run: run,
        stepName: stepName,
        commands: commands,
      );

      expect(changed.id, run.id);
      expect(changed.status, run.status);
      expect(changed.finishedAt, run.finishedAt);
      expect(changed.steps, hasLength(steps.length));
      for (int index = 0; index < steps.length; index += 1) {
        final RunStep after = changed.steps[index];
        if (steps[index].name == stepName) {
          expect(after.name, stepName);
          expect(after.status, steps[index].status);
          expect(after.slashCommands, commands);
        } else {
          expect(after, same(steps[index]));
        }
      }
    }
  });
}
