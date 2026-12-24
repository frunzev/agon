import 'package:flutter_test/flutter_test.dart';

const String _lineName = 'line';

String describeFileLine(int number) => '$_lineName $number';

String writeNumberedLines(int count) {
  return <String>[
    for (int number = 1; number <= count; number += 1)
      describeFileLine(number),
  ].join('\n');
}

Finder findCodeLine(String text) => find.text(text, findRichText: true);
