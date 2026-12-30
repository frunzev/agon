import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/typed_text.dart';
import 'package:agent_orchestration/shared/agon/agon_typing.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const Duration _nearlyDone = Duration(milliseconds: 20);

String _randomSentence(Random random) {
  final String topic = randomWordPhrase(random).trim();
  return 'Cover $topic links ${random.nextInt(99)}';
}

String _readMarkedWords(WidgetTester tester, Color mark) {
  final StringBuffer marked = StringBuffer();
  final RichText shown = tester.widget(
    find
        .descendant(
          of: find.byType(TypedText),
          matching: find.byType(RichText),
        )
        .first,
  );
  shown.text.visitChildren((InlineSpan span) {
    if (span is TextSpan && span.style?.backgroundColor == mark) {
      marked.write(span.text);
    }
    return true;
  });
  return marked.toString();
}

void main() {
  testWidgets('test_build_typed_part_property_marks_the_newest_sentence', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(270331);
    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final List<String> sentences = <String>[
        for (int number = 0; number <= random.nextInt(3); number += 1)
          _randomSentence(random),
      ];
      final String text = sentences.join('. ');
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpScrollableAtWidth(
        tester,
        width: desktopWidth,
        child: TypedText(text),
      );
      final AppColors colors = tester.element(find.byType(TypedText)).colors;

      await tester.pump(measureTyping(text) - _nearlyDone);
      final String marked = _readMarkedWords(tester, colors.actionTint);
      expect(marked, isNotEmpty);
      expect(sentences.last.startsWith(marked), isTrue, reason: marked);

      await tester.pump(_nearlyDone * 2);
      expect(_readMarkedWords(tester, colors.actionTint), isEmpty);
      expect(find.text(text), findsOneWidget);
    }
  });
}
