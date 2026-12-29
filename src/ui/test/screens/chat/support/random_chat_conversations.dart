import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const Size tallChatWindow = Size(1400, 12000);
const int _repeatedWordCount = 120;
const int _unbrokenWordLength = 600;

final List<String> _awkwardChatTexts = <String>[
  'שלום, הבנייה עברה בהצלחה',
  'مرحبا، فشل البناء في الخطوة الثانية',
  '\u202eright to left override',
  '\u{1F469}\u{200D}\u{1F4BB} pushed the fix',
  'é and ñ',
  'line one\nline two\n\nline four',
  'release ' * _repeatedWordCount,
  'x' * _unbrokenWordLength,
];

String randomChatText(Random random) {
  if (random.nextBool()) {
    return pickOne(random, _awkwardChatTexts);
  }
  return randomHostileText(random);
}

String markChatText(int index, String text) => 'm$index $text';

Future<void> pumpChatWidget(
  WidgetTester tester, {
  required Size size,
  required Widget child,
}) async {
  useViewSize(tester, size);
  await tester.pumpWidget(
    wrapInApp(child, platform: platformMeantByWidth(size.width)),
  );
  await tester.pump();
}
