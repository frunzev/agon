import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/chat/chat_message_views.dart';
import 'package:agent_orchestration/theme/app_colors.dart';

import '../../bridge/support/hostile_texts.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _longestWordRepeat = 60;

ChatMessage _randomNote(Random random, {required String text}) {
  return ChatMessage(
    at: DateTime.utc(2026, 11, 11, 10, random.nextInt(60)),
    author: ChatAuthor.tool,
    text: text,
    isError: random.nextBool(),
    waitingToSend: false,
  );
}

String _randomLongNoteText(Random random) {
  final String unbrokenWord = 'x' * (1 + random.nextInt(_longestWordRepeat));
  final String hostileText = randomHostileText(random);
  final String phrase = randomWordPhrase(random);
  return '$hostileText $unbrokenWord $phrase';
}

Future<double> _pumpNote(
  WidgetTester tester,
  Random random,
  ChatMessage note,
) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  await pumpScrollableAtWidth(
    tester,
    width: width,
    child: ToolNoteView(note: note),
  );
  return width;
}

Text _findNoteText(WidgetTester tester, String text) {
  return tester.widget<Text>(find.text(text));
}

void main() {
  testWidgets('test_tool_note_view_build_property_shows_the_whole_note', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(80021);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String noteText = _randomLongNoteText(random);
      await _pumpNote(tester, random, _randomNote(random, text: noteText));

      final Text shown = _findNoteText(tester, noteText);
      expect(shown.maxLines, isNull);
      expect(shown.overflow, isNot(TextOverflow.ellipsis));
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_tool_note_view_build_property_stays_inside_the_width', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(80022);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String noteText = _randomLongNoteText(random);
      final double width = await _pumpNote(
        tester,
        random,
        _randomNote(random, text: noteText),
      );

      final Rect noteRect = tester.getRect(find.text(noteText));
      expect(noteRect.right, lessThanOrEqualTo(width));
      expect(noteRect.left, greaterThanOrEqualTo(0));
    }
  });

  testWidgets('test_tool_note_view_build_property_failures_read_as_danger', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(80023);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ChatMessage note = _randomNote(
        random,
        text: randomWordPhrase(random),
      );
      await _pumpNote(tester, random, note);

      final Color? color = _findNoteText(tester, note.text).style?.color;
      expect(color, note.isError ? AppColors.danger : AppColors.inkMuted);
    }
  });
}
