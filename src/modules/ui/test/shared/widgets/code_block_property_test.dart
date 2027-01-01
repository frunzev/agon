import 'dart:math';

import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const int _mostLines = 5;
const int _longestGap = 400;
const double _leastWidth = 200;

String _randomLongLine(Random random) {
  final String gap = pickOne(random, <String>[' ', 'x', '-']);
  final String middle = gap * random.nextInt(_longestGap);
  return '${randomText(random)}$middle${randomText(random)}';
}

void main() {
  testWidgets('test_code_block_property_every_line_ends_inside_the_block', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2029101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<CodeBlockLine> lines = <CodeBlockLine>[
        for (int line = 0; line <= random.nextInt(_mostLines); line += 1)
          CodeBlockLine(_randomLongLine(random)),
      ];
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: _leastWidth, most: widestWidth),
        child: CodeBlock.wrapped(lines: lines),
      );

      final Rect block = tester.getRect(find.byType(CodeBlock));
      expect(find.byType(Scrollable), findsOneWidget);
      for (final Element text in find.byType(Text).evaluate()) {
        final Rect place = tester.getRect(find.byWidget(text.widget));
        expect(place.right, lessThanOrEqualTo(block.right));
      }
    }
  });
}
