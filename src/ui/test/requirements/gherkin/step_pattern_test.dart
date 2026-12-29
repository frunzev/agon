import 'package:flutter_test/flutter_test.dart';

import 'feature_rendering.dart';
import 'step_pattern.dart';

List<Object>? _matched(String pattern, String stepText) {
  return describeCaptures(matchStepPattern(pattern, stepText));
}

void main() {
  test('a string placeholder captures the quoted text', () {
    final List<Object>? captures = _matched(
      'the runner {string} is paired',
      'the runner "office-pc" is paired',
    );

    expect(captures, <Object>[
      <String>['office-pc'],
      <int>[],
    ]);
  });

  test('an int placeholder captures the whole number', () {
    final List<Object>? captures = _matched(
      'ran it with {int} lines',
      'ran it with 500 lines',
    );

    expect(captures, <Object>[
      <String>[],
      <int>[500],
    ]);
  });

  test('texts and numbers keep their own order', () {
    final List<Object>? captures = _matched(
      '{string} has {int} tasks and {string} has {int}',
      '"a" has 2 tasks and "" has 7',
    );

    expect(captures, <Object>[
      <String>['a', ''],
      <int>[2, 7],
    ]);
  });

  test('only the whole text matches', () {
    expect(_matched('a step', 'a step more'), isNull);
    expect(_matched('a step more', 'a step'), isNull);
    expect(_matched('a step', 'a step'), <Object>[<String>[], <int>[]]);
  });

  test('a string placeholder needs quotes', () {
    expect(_matched('the runner {string}', 'the runner office-pc'), isNull);
  });

  test('an int placeholder takes only digits', () {
    expect(_matched('{int} lines', '-5 lines'), isNull);
    expect(_matched('{int} lines', 'five lines'), isNull);
    expect(_matched('{int} lines', ' lines'), isNull);
    expect(_matched('{int} lines', '99999999999999999999 lines'), isNull);
  });

  test('other braces are plain text', () {
    expect(_matched('a {name} b', 'a {name} b'), <Object>[
      <String>[],
      <int>[],
    ]);
  });
}
