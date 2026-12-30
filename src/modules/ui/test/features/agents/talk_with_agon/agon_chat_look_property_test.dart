import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_item_card.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'support/fixed_agon_chat.dart';

const double _lineHeight = AppFontSizes.body * AppLineHeights.body;
const double _messageGap = 16;
const double _tolerance = 1;
const DeviceId _device = DeviceId('this-computer');

void _useRandomWidth(WidgetTester tester, Random random) {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  useViewSize(tester, Size(width, desktopHeight));
}

double _measureTextHeight(WidgetTester tester, String words) {
  final Finder text = find.textContaining(words, findRichText: true);
  return tester.getSize(text.first).height;
}

void main() {
  testWidgets('test_build_property_messages_have_the_normal_line_height', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270301);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String question = 'ask ${random.nextInt(1000)}';
      final String answer = 'say ${random.nextInt(1000)}';
      _useRandomWidth(tester, random);
      await pumpAgonChat(tester, AgonTurn.answered, <ChatMessage>[
        writeAgonChatMessage(ChatAuthor.you, question),
        writeAgonChatMessage(ChatAuthor.agent, answer),
      ]);

      for (final String words in <String>[question, answer]) {
        expect(
          _measureTextHeight(tester, words),
          closeTo(_lineHeight, _tolerance),
        );
      }
    }
  });

  testWidgets('test_build_property_the_last_message_ends_the_chat', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270302);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      _useRandomWidth(tester, random);
      await pumpAgonChat(tester, AgonTurn.answered, <ChatMessage>[
        for (int number = 0; number <= random.nextInt(4); number += 1)
          writeAgonChatMessage(ChatAuthor.you, 'words $number'),
      ]);

      final Rect lastMessage = tester.getRect(
        find.byType(UserMessageView).first,
      );
      final Rect messages = tester.getRect(find.byType(ListView));
      expect(messages.bottom, closeTo(lastMessage.bottom, _tolerance));
    }
  });

  testWidgets('test_build_property_a_read_message_has_no_mark', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270304);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int messageCount = 1 + random.nextInt(4);
      _useRandomWidth(tester, random);
      await pumpAgonChat(tester, AgonTurn.answered, <ChatMessage>[
        for (int number = 0; number < messageCount; number += 1)
          writeAgonChatMessage(
            ChatAuthor.you,
            'words $number',
          ).withReadAt(DateTime.utc(2026)),
      ]);

      expect(find.byType(UserMessageView), findsNWidgets(messageCount));
      expect(find.text(readMessageText), findsNothing);
    }
  });

  testWidgets('test_build_property_item_cards_stand_like_messages', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270303);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int cardCount = 2 + random.nextInt(3);
      final AgonNote note = AgonResultsNote(<AgonResult>[
        for (int number = 0; number < cardCount; number += 1)
          AgonResult(
            command: 'open',
            item: AgonItem(
              kind: pickOne(random, AgonItemKind.values),
              id: 'id-$number',
              title: 'item $number',
            ),
            reply: null,
            problem: null,
          ),
      ]);
      _useRandomWidth(tester, random);
      await pumpAgonChat(tester, AgonTurn.answered, <ChatMessage>[
        writeAgonChatMessage(
          ChatAuthor.you,
          writeAgonNote(note, writtenOn: _device),
        ),
      ]);

      final Finder cards = find.byType(AgonItemCard);
      expect(cards, findsNWidgets(cardCount));
      for (int index = 1; index < cardCount; index += 1) {
        final double above = tester.getRect(cards.at(index - 1)).bottom;
        final double top = tester.getRect(cards.at(index)).top;
        expect(top - above, closeTo(_messageGap, _tolerance));
      }
    }
  });
}
