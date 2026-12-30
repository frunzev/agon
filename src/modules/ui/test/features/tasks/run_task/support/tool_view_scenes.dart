import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../shared/chat/support/long_tool_texts.dart';

export '../../../../support/screens/runner_settings_screen_checks.dart'
    show pumpAtRandomWidth;

const double textTolerance = 0.5;
const int largestBlockLines = 80;

void expectEveryTextInside(WidgetTester tester, double width) {
  for (final Element element in find.byType(RichText).evaluate()) {
    final Rect box = tester.getRect(find.byWidget(element.widget));
    expect(box.right, lessThanOrEqualTo(width + textTolerance));
  }
}

String randomTallText(Random random) {
  final int lineCount = 1 + random.nextInt(largestBlockLines);
  return <String>[
    for (int index = 0; index < lineCount; index += 1)
      'line $index ${randomLongToolText(random)}',
  ].join('\n');
}
