import 'dart:math';

import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/chat_fixtures.dart';
import 'support/chat_inputs.dart';

const String _typePrefix = 'test_fake_chat_repository';
const int _longestSequence = 10;
const RunId _unseededRunId = RunId('${otherChatRunPrefix}0');

void main() {
  test('${_typePrefix}_constructor_property_finds_every_seeded_'
      'conversation', () {
    final Random random = seededRandom(64001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ChatFixture fixture = buildChatFixture(random);

      expectConversationsKept(fixture.repository, fixture.seeded);
    }
  });

  test('${_typePrefix}_constructor_property_ignores_later_caller_'
      'changes', () {
    final Random random = seededRandom(64002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Conversation> seeded = randomConversations(random);
      final List<Conversation> atConstruction = List<Conversation>.of(seeded);
      final ChatFixture fixture = buildChatFixtureOver(random, seeded);

      seeded.add(randomConversation(random, _unseededRunId));
      seeded.removeAt(0);
      if (random.nextBool()) {
        seeded.clear();
      }

      expectConversationsKept(fixture.repository, atConstruction);
      expect(
        fixture.repository.findConversation(_unseededRunId).messages,
        orderedEquals(fixture.runs.findRun(_unseededRunId).chat),
      );
    }
  });

  test('${_typePrefix}_constructor_property_unknown_runs_are_not_'
      'found', () {
    final Random random = seededRandom(64003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final MissingChatRun missing = buildChatFixtureWithMissingRun(random);

      expect(
        () => missing.fixture.repository.findConversation(missing.runId),
        throwsA(isA<RecordNotFound>()),
      );
    }
  });

  test('${_typePrefix}_find_conversation_property_reading_changes_'
      'nothing', () {
    final Random random = seededRandom(64004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ChatFixture fixture = buildChatFixture(random);
      final RunId runId = pickChatRunId(random, fixture.seeded);

      final Conversation firstRead = fixture.repository.findConversation(
        runId,
      );
      final Conversation secondRead = fixture.repository.findConversation(
        runId,
      );

      expectSameConversation(secondRead, firstRead);
      expect(fixture.notifications.count, 0);
    }
  });

  test('${_typePrefix}_find_conversation_property_ends_with_every_sent_'
      'message', () async {
    final Random random = seededRandom(64005);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ChatFixture fixture = buildChatFixture(random);
      final RunId runId = pickChatRunId(random, fixture.seeded);
      final List<String> before = listChatTexts(
        fixture.repository.findConversation(runId).messages,
      );
      final List<String> sentTexts = <String>[];
      final int count = random.nextInt(_longestSequence);

      for (int message = 0; message < count; message += 1) {
        final String text = randomChatMessageText(random);
        await fixture.repository.sendMessage(runId, text);
        sentTexts.add(text.trim());
      }

      expect(
        listChatTexts(fixture.repository.findConversation(runId).messages),
        orderedEquals(<String>[...before, ...sentTexts]),
      );
    }
  });
}
