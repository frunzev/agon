import 'dart:math';

import 'package:agent_orchestration/shared/content/markdown_effort.dart';
import 'package:agent_orchestration/shared/content/markdown_view.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _longestSaidText = 16000;
const int _mostLevels = 60;
const Duration _longestBuild = Duration(seconds: 1);
const List<String> _openers = <String>[
  '- ',
  '* ',
  '+ ',
  '1. ',
  '7) ',
  '> ',
  '>',
  '- > ',
  '1. - ',
];
const List<String> _backtickRuns = <String>['`', '``', '```', '````'];

String _repeatTo(String part, int length) {
  return part * (length ~/ part.length);
}

String _writeStairs(Random random, int length) {
  final StringBuffer text = StringBuffer();
  final String marker = pickOne(random, <String>['- ', '* ', '+ ']);
  for (int level = 0; text.length < length; level += 1) {
    text.writeln('${'  ' * level}${marker}level $level');
  }
  return text.toString();
}

String _writeBackticks(Random random, int length) {
  final StringBuffer text = StringBuffer();
  while (text.length < length) {
    text.write('${pickOne(random, _backtickRuns)} ');
  }
  return text.toString();
}

void main() {
  testWidgets('test_markdown_view_property_no_short_text_holds_up_the_app', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270301);
    final List<String> texts = <String>[
      for (final String opener in _openers) ...<String>[
        _repeatTo(opener, _longestSaidText),
        opener * (_mostLevels ~/ opener.trim().split(' ').length),
      ],
      _writeStairs(random, _longestSaidText),
      _writeBackticks(random, _longestSaidText),
    ];

    for (final String text in texts) {
      await tester.pumpWidget(const SizedBox.shrink());
      final Stopwatch building = Stopwatch()..start();
      await tester.pumpWidget(
        wrapInApp(
          SingleChildScrollView(child: MarkdownView(text: '${text}end')),
          platform: TargetPlatform.macOS,
        ),
      );
      building.stop();

      expect(tester.takeException(), isNull);
      expect(
        building.elapsed,
        lessThan(_longestBuild),
        reason: '${text.length} x ${text.substring(0, 12)}',
      );
    }
  });

  test('test_is_too_much_markdown_property_usual_texts_are_drawn', () {
    final Random random = seededRandom(270302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int depth = random.nextInt(_mostLevels ~/ 3);
      final String text = <String>[
        for (int level = 0; level < depth; level += 1)
          '${'  ' * level}- entry `code` ${randomWordPhrase(random)}',
        '',
        '```',
        '${' ' * random.nextInt(400)}- deep in a code block',
        '```',
      ].take(depth + random.nextInt(2)).join('\n');

      expect(isTooMuchMarkdown(text), isFalse, reason: text);
    }
  });
}
