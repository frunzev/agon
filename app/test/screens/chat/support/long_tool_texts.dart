import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _shortestLongText = 120;
const int _longestExtraLength = 600;
const List<String> _pathParts = <String>[
  'src',
  'lib',
  'very_long_directory_name_without_any_spaces_at_all',
  'Ünïcødé-Ordner',
  'données',
  '目录',
  'node_modules',
  'components',
];
const List<String> _commandWords = <String>[
  'npm',
  'run',
  'test',
  '--',
  '--reporter=verbose',
  'grep',
  '-rn',
  '"café au lait"',
  '&&',
  'xcodebuild',
  '-scheme',
  'App',
];
const String _wordWithoutBreaks =
    'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789';

String _repeatUntilLong(Random random, String Function() buildPart) {
  final int wantedLength =
      _shortestLongText + random.nextInt(_longestExtraLength);
  final StringBuffer buffer = StringBuffer();
  while (buffer.length < wantedLength) {
    buffer.write(buildPart());
  }
  return buffer.toString();
}

String randomLongPath(Random random) {
  return _repeatUntilLong(random, () => '${pickOne(random, _pathParts)}/');
}

String randomLongCommand(Random random) {
  return _repeatUntilLong(random, () => '${pickOne(random, _commandWords)} ');
}

String randomTextWithoutSpaces(Random random) {
  return _repeatUntilLong(random, () => _wordWithoutBreaks);
}

String randomLongToolText(Random random) {
  return switch (random.nextInt(4)) {
    0 => randomLongPath(random),
    1 => randomLongCommand(random),
    2 => randomTextWithoutSpaces(random),
    _ => _repeatUntilLong(random, () => '${randomText(random)} '),
  };
}

String readShownText(WidgetTester tester) {
  final StringBuffer shown = StringBuffer();
  for (final Element element in find.byType(RichText).evaluate()) {
    final RichText richText = element.widget as RichText;
    shown.writeln(richText.text.toPlainText());
  }
  return shown.toString();
}

void expectNothingIsCutOff(WidgetTester tester) {
  for (final Element element in find.byType(RichText).evaluate()) {
    final RichText richText = element.widget as RichText;
    expect(richText.overflow, isNot(TextOverflow.ellipsis));
    expect(richText.maxLines, isNull);
    expect(richText.softWrap, isTrue);
  }
  expect(tester.takeException(), isNull);
}
