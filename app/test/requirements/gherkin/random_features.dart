import 'dart:math';

import '../../support/random_inputs.dart';
import 'feature_model.dart';

const String lowercaseLetters = 'abcdefghijklmnopqrstuvwxyz';
const String _stepCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789"';
const int _largestWordLength = 6;
const int _largestNameWordCount = 3;
const int _largestStepWordCount = 4;
const int _largestCellWordCount = 2;
const int _largestColumnCount = 3;
const int _largestRowCount = 3;
const int _largestTagCount = 2;
const int _largestStepCount = 4;
const int _largestScenarioCount = 3;
const int _largestRuleCount = 2;

int randomCount(Random random, {required int least, required int most}) {
  return least + random.nextInt(most - least + 1);
}

String randomCharacters(
  Random random,
  String alphabet, {
  required int least,
  required int most,
}) {
  final int length = randomCount(random, least: least, most: most);
  final StringBuffer buffer = StringBuffer();
  for (int i = 0; i < length; i += 1) {
    buffer.write(alphabet[random.nextInt(alphabet.length)]);
  }
  return buffer.toString();
}

String randomWord(Random random) {
  return randomCharacters(
    random,
    lowercaseLetters,
    least: 1,
    most: _largestWordLength,
  );
}

String _randomWords(
  Random random,
  String alphabet, {
  required int least,
  required int most,
}) {
  final int wordCount = randomCount(random, least: least, most: most);
  final List<String> words = <String>[];
  for (int i = 0; i < wordCount; i += 1) {
    words.add(
      randomCharacters(random, alphabet, least: 1, most: _largestWordLength),
    );
  }
  return words.join(' ');
}

String randomName(Random random) {
  return _randomWords(
    random,
    lowercaseLetters,
    least: 1,
    most: _largestNameWordCount,
  );
}

String randomStepText(Random random) {
  return _randomWords(
    random,
    _stepCharacters,
    least: 1,
    most: _largestStepWordCount,
  );
}

String randomCell(Random random) {
  return _randomWords(
    random,
    _stepCharacters,
    least: 0,
    most: _largestCellWordCount,
  );
}

String randomTag(Random random) => '@${randomWord(random)}';

DataTable randomTable(Random random) {
  final int columnCount = randomCount(
    random,
    least: 1,
    most: _largestColumnCount,
  );
  final int rowCount = randomCount(random, least: 0, most: _largestRowCount);
  final DataTable table = <List<String>>[];
  for (int row = 0; row < rowCount; row += 1) {
    final List<String> cells = <String>[];
    for (int column = 0; column < columnCount; column += 1) {
      cells.add(randomCell(random));
    }
    table.add(cells);
  }
  return table;
}

Step randomStep(Random random) {
  return Step(
    kind: pickOne(random, StepKind.values),
    text: randomStepText(random),
    table: randomTable(random),
  );
}

Scenario randomScenario(Random random) {
  final int tagCount = randomCount(random, least: 0, most: _largestTagCount);
  final int stepCount = randomCount(random, least: 1, most: _largestStepCount);
  return Scenario(
    name: randomName(random),
    tags: <String>[for (int i = 0; i < tagCount; i += 1) randomTag(random)],
    steps: <Step>[for (int i = 0; i < stepCount; i += 1) randomStep(random)],
    line: 0,
  );
}

Rule randomRule(Random random) {
  final int scenarioCount = randomCount(
    random,
    least: 1,
    most: _largestScenarioCount,
  );
  return Rule(
    name: randomName(random),
    scenarios: <Scenario>[
      for (int i = 0; i < scenarioCount; i += 1) randomScenario(random),
    ],
  );
}

Feature randomFeature(Random random) {
  final int ruleCount = randomCount(random, least: 1, most: _largestRuleCount);
  return Feature(
    name: randomName(random),
    rules: <Rule>[for (int i = 0; i < ruleCount; i += 1) randomRule(random)],
  );
}
