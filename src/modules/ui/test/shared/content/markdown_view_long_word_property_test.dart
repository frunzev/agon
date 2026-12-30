import 'dart:math';

import 'package:agent_orchestration/shared/content/markdown_view.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const String _wordCharacters =
    'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789-_.+';
const List<int> _longestWords = <int>[20000, 200000, 1000000];
const Duration _longestBuild = Duration(seconds: 10);

String _writeWord(Random random, int length) {
  final int differentCharacters = 1 + random.nextInt(_wordCharacters.length);
  final StringBuffer word = StringBuffer();
  for (int i = 0; i < length; i += 1) {
    word.write(_wordCharacters[random.nextInt(differentCharacters)]);
  }
  return word.toString();
}

void main() {
  testWidgets('test_markdown_view_build_property_a_long_word_is_shown_at_'
      'once', (WidgetTester tester) async {
    final Random random = seededRandom(270291);

    for (final int longest in _longestWords) {
      final int length = longest - random.nextInt(longest ~/ 10);
      final String text = 'before ${_writeWord(random, length)}';
      final Widget page = wrapInApp(
        SingleChildScrollView(child: MarkdownView(text: text)),
        platform: pickOne(random, TargetPlatform.values),
      );

      final Stopwatch building = Stopwatch()..start();
      await tester.pumpWidget(page);
      building.stop();

      final RichText shown = tester
          .widgetList<RichText>(find.byType(RichText))
          .last;
      expect(shown.text.toPlainText() == text, isTrue, reason: '$length');
      expect(building.elapsed, lessThan(_longestBuild), reason: '$length');
    }
  });
}
