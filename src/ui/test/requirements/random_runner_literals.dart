import 'dart:math';

const String _firstRunnerLiteral = 'office-pc';
const String _secondRunnerLiteral = 'home-pc';
const String _firstTaskLiteral = 'Fix login';
const String _secondTaskLiteral = 'Write docs';
const String _lowercaseLetters = 'abcdefghijklmnopqrstuvwxyz';
const int _shortestNameWord = 3;
const int _longestNameWord = 8;
const int _shortestNameEnding = 2;
const int _longestNameEnding = 4;
const int _textsPerLiteralKind = 2;

typedef TextGenerator = String Function(Random random);

String _randomLowercaseWord(
  Random random, {
  required int shortest,
  required int longest,
}) {
  final int length = shortest + random.nextInt(longest - shortest + 1);
  final StringBuffer word = StringBuffer();
  for (int i = 0; i < length; i += 1) {
    final int letterIndex = random.nextInt(_lowercaseLetters.length);
    word.write(_lowercaseLetters[letterIndex]);
  }
  return word.toString();
}

String randomRunnerName(Random random) {
  final String start = _randomLowercaseWord(
    random,
    shortest: _shortestNameWord,
    longest: _longestNameWord,
  );
  final String ending = _randomLowercaseWord(
    random,
    shortest: _shortestNameEnding,
    longest: _longestNameEnding,
  );
  return '$start-$ending';
}

String randomTaskTitle(Random random) {
  final String verb = _randomLowercaseWord(
    random,
    shortest: _shortestNameWord,
    longest: _longestNameWord,
  );
  final String subject = _randomLowercaseWord(
    random,
    shortest: _shortestNameWord,
    longest: _longestNameWord,
  );
  final String capitalizedVerb =
      '${verb[0].toUpperCase()}${verb.substring(1)}';
  return '$capitalizedVerb $subject';
}

List<String> randomDistinctTexts(
  Random random, {
  required int count,
  required TextGenerator generateText,
}) {
  final Set<String> texts = <String>{};
  while (texts.length < count) {
    texts.add(generateText(random));
  }
  return texts.toList();
}

Map<String, String> randomRunnerLiteralReplacements(Random random) {
  final List<String> runnerNames = randomDistinctTexts(
    random,
    count: _textsPerLiteralKind,
    generateText: randomRunnerName,
  );
  final List<String> taskTitles = randomDistinctTexts(
    random,
    count: _textsPerLiteralKind,
    generateText: randomTaskTitle,
  );

  return <String, String>{
    _firstRunnerLiteral: runnerNames[0],
    _secondRunnerLiteral: runnerNames[1],
    _firstTaskLiteral: taskTitles[0],
    _secondTaskLiteral: taskTitles[1],
  };
}
