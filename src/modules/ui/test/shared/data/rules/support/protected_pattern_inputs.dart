import 'dart:math';

import '../../../../support/random_character_texts.dart';
import '../../../../support/random_inputs.dart';

const String _nameCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789-_*?[]é';
const List<String> _placePrefixes = <String>['', '~/', '/'];
const int _longestName = 8;
const int _mostSegments = 4;
const int _mostPatterns = 12;
final RegExp _asciiLetter = RegExp('[a-zA-Z]');

String flipAsciiCase(String pattern) {
  return pattern.replaceAllMapped(_asciiLetter, (Match letter) {
    final String character = letter[0]!;
    final String lowercase = character.toLowerCase();
    if (character == lowercase) {
      return character.toUpperCase();
    }
    return lowercase;
  });
}

String randomPatternName(Random random) {
  return randomTextOfCharacters(
    random,
    characters: _nameCharacters,
    longest: _longestName,
  );
}

String randomValidPattern(Random random) {
  final int segmentCount = 1 + random.nextInt(_mostSegments);
  final List<String> segments = <String>[
    for (int i = 0; i < segmentCount; i += 1) randomPatternName(random),
  ];
  return '${pickOne(random, _placePrefixes)}${segments.join('/')}';
}

List<String> randomDistinctPatterns(Random random) {
  final int count = 1 + random.nextInt(_mostPatterns);
  final Set<String> patterns = <String>{};
  while (patterns.length < count) {
    patterns.add(randomValidPattern(random));
  }
  return patterns.toList();
}
