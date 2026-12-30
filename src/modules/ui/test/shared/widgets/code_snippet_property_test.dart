import 'dart:math';

import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/code_snippet.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_width_pages.dart';
import '../../support/widget_harness.dart';

const double _codeSize = 14;
const double _codeLineHeight = 24.5;

List<SnippetLine> _randomLines(Random random) {
  final bool hasNumbers = random.nextBool();
  return <SnippetLine>[
    for (int index = 0; index < 1 + random.nextInt(8); index += 1)
      SnippetLine(
        number: hasNumbers ? 100 + index : null,
        change: pickOne(random, LineChange.values),
        spans: <InlineSpan>[TextSpan(text: 'code line $index')],
      ),
  ];
}

void main() {
  testWidgets('test_code_snippet_property_shows_lines_numbers_and_counts', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142031);
    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final List<SnippetLine> lines = _randomLines(random);
      final int addedCount = random.nextInt(3);
      final int removedCount = random.nextInt(3);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: CodeSnippet(
          name: 'lib/${randomWordPhrase(random)}.dart',
          lines: lines,
          copiedText: '',
          addedCount: addedCount,
          removedCount: removedCount,
        ),
      );

      expect(tester.takeException(), isNull);
      expect(
        find.text('+$addedCount'),
        addedCount == 0 ? findsNothing : findsOneWidget,
      );
      expect(
        find.text('−$removedCount'),
        removedCount == 0 ? findsNothing : findsOneWidget,
      );
      for (int index = 0; index < lines.length; index += 1) {
        expect(find.text('code line $index'), findsOneWidget);
        expect(
          find.text('${100 + index}'),
          lines[index].number == null ? findsNothing : findsOneWidget,
        );
      }
    }
  });

  testWidgets('test_code_snippet_property_code_is_larger_than_small_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142033);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpAtRandomWidth(
        tester,
        random,
        child: CodeSnippet(
          name: 'release.rb',
          lines: _randomLines(random),
          copiedText: '',
        ),
      );

      final RenderParagraph code = tester.renderObject(
        find.text('code line 0'),
      );
      final TextStyle style = code.text.style!;
      final double fontSize = code.textScaler.scale(style.fontSize!);

      expect(fontSize, moreOrLessEquals(_codeSize));
      expect(fontSize * style.height!, moreOrLessEquals(_codeLineHeight));
    }
  });

  testWidgets('test_code_snippet_property_copy_takes_the_whole_text', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1142032);
    final List<Object?> copiedTexts = <Object?>[];
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (MethodCall call) async {
        if (call.method == 'Clipboard.setData') {
          copiedTexts.add((call.arguments as Map<Object?, Object?>)['text']);
        }
        return null;
      },
    );
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String copiedText = randomText(random);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: CodeSnippet(
          name: 'release.rb',
          lines: _randomLines(random),
          copiedText: copiedText,
        ),
      );

      await tester.tap(find.text(copyCodeLabel));
      await tester.pump();

      expect(copiedTexts.last, copiedText);
    }
    expect(copiedTexts, hasLength(widgetPropertyIterations));
  });
}
