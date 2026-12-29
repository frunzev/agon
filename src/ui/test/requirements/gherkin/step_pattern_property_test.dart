import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_rendering.dart';
import 'random_features.dart';
import 'step_pattern.dart';

const String _literalCharacters = 'abcdefghijklmnopqrstuvwxyz ';
const String _quotedCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789 .:/-';
const String _digits = '0123456789';
const int _largestPieceCount = 6;
const int _largestGeneratedNumber = 1 << 32;

final class _RenderedStep {
  final StringBuffer pattern = StringBuffer();
  final StringBuffer stepText = StringBuffer();
  final List<String> texts = <String>[];
  final List<int> numbers = <int>[];
}

String _randomLiteral(Random random) {
  return randomCharacters(random, _literalCharacters, least: 1, most: 6);
}

_RenderedStep _randomRenderedStep(Random random) {
  final _RenderedStep rendered = _RenderedStep();
  final int pieceCount = random.nextInt(_largestPieceCount + 1);
  bool isAfterNumber = false;
  for (int i = 0; i < pieceCount; i += 1) {
    final int pieceKind = random.nextInt(3);
    if (pieceKind == 0 || (pieceKind == 2 && isAfterNumber)) {
      final String literal = _randomLiteral(random);
      rendered.pattern.write(literal);
      rendered.stepText.write(literal);
      isAfterNumber = false;
    } else if (pieceKind == 1) {
      final String value = randomCharacters(
        random,
        _quotedCharacters,
        least: 0,
        most: 10,
      );
      rendered.pattern.write('{string}');
      rendered.stepText.write('"$value"');
      rendered.texts.add(value);
      isAfterNumber = false;
    } else {
      final int number = random.nextInt(_largestGeneratedNumber);
      rendered.pattern.write('{int}');
      rendered.stepText.write(number);
      rendered.numbers.add(number);
      isAfterNumber = true;
    }
  }
  return rendered;
}

void main() {
  test('test_match_step_pattern_property_captures_exactly_the_values', () {
    final Random random = seededRandom(401);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _RenderedStep rendered = _randomRenderedStep(random);

      final StepCaptures? captures = matchStepPattern(
        '${rendered.pattern}',
        '${rendered.stepText}',
      );

      expect(describeCaptures(captures), <Object>[
        rendered.texts,
        rendered.numbers,
      ]);
    }
  });

  test('test_match_step_pattern_property_extra_text_never_matches', () {
    final Random random = seededRandom(402);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _RenderedStep rendered = _randomRenderedStep(random);
      final String extra = randomWord(random);
      final String pattern = '${rendered.pattern}';

      expect(matchStepPattern(pattern, '${rendered.stepText} $extra'), isNull);
      expect(matchStepPattern(pattern, '$extra ${rendered.stepText}'), isNull);
    }
  });

  test('test_match_step_pattern_property_plain_text_matches_only_itself', () {
    final Random random = seededRandom(403);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String pattern = randomCharacters(
        random,
        _literalCharacters,
        least: 0,
        most: 4,
      );
      final String stepText = random.nextBool()
          ? pattern
          : randomCharacters(random, _literalCharacters, least: 0, most: 4);

      final StepCaptures? captures = matchStepPattern(pattern, stepText);

      final List<Object>? expected = pattern == stepText
          ? <Object>[<String>[], <int>[]]
          : null;
      expect(describeCaptures(captures), expected);
    }
  });

  test('test_take_quoted_text_property_unquoted_text_never_matches', () {
    final Random random = seededRandom(404);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String prefix = _randomLiteral(random);
      final String value = randomWord(random);

      expect(matchStepPattern('$prefix{string}', '$prefix$value'), isNull);
    }
  });

  test('test_take_quoted_text_property_an_unclosed_quote_never_matches', () {
    final Random random = seededRandom(405);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String prefix = _randomLiteral(random);
      final String value = randomCharacters(
        random,
        _quotedCharacters,
        least: 0,
        most: 10,
      );

      expect(matchStepPattern('$prefix{string}', '$prefix"$value'), isNull);
    }
  });

  test('test_take_whole_number_property_words_never_match', () {
    final Random random = seededRandom(406);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String prefix = _randomLiteral(random);
      final String word =
          pickOne(random, <String>['-', 'a', 'z', 'x']) +
          randomCharacters(random, _digits, least: 0, most: 6);

      expect(matchStepPattern('$prefix{int}', '$prefix$word'), isNull);
    }
  });
}
