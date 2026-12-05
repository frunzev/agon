import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_model.dart';
import 'literal_variation.dart';
import 'feature_rendering.dart';
import 'random_features.dart';

const String _uppercaseLetters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ';
const String _replacementCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789 ';
const int _largestLiteralCount = 4;
const int _largestPieceCount = 6;

String _randomLiteral(Random random) {
  return randomCharacters(random, _uppercaseLetters, least: 2, most: 6);
}

String _randomReplacement(Random random) {
  return randomCharacters(random, _replacementCharacters, least: 0, most: 8);
}

List<int?> _randomTemplate(Random random) {
  final int pieceCount = randomCount(
    random,
    least: 1,
    most: _largestPieceCount,
  );
  final List<int?> template = <int?>[];
  for (int i = 0; i < pieceCount; i += 1) {
    final bool isFiller = random.nextBool();
    template.add(isFiller ? null : random.nextInt(_largestLiteralCount));
  }
  return template;
}

String _fillText(
  List<int?> template,
  List<String> fillers,
  List<String> values,
) {
  final List<String> pieces = <String>[];
  for (int index = 0; index < template.length; index += 1) {
    final int? literalIndex = template[index];
    pieces.add(
      literalIndex == null
          ? fillers[index]
          : values[literalIndex % values.length],
    );
  }
  return pieces.join(' ');
}

Scenario _oneStepScenario(String text, String cell) {
  return Scenario(
    name: 'S',
    tags: const <String>['@server'],
    steps: <Step>[
      Step(
        kind: StepKind.when,
        text: text,
        table: <List<String>>[
          <String>[cell],
        ],
      ),
    ],
    line: 9,
  );
}

Map<String, String> _randomLiteralMap(Random random, {required int least}) {
  final int count = randomCount(
    random,
    least: least,
    most: _largestLiteralCount,
  );
  return <String, String>{
    for (int i = 0; i < count; i += 1)
      _randomLiteral(random): _randomReplacement(random),
  };
}

void main() {
  test('test_vary_scenario_literals_property_replaces_every_occurrence', () {
    final Random random = seededRandom(501);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Map<String, String> replacements = _randomLiteralMap(
        random,
        least: 1,
      );
      final List<String> literals = replacements.keys.toList();
      final List<String> values = replacements.values.toList();
      final List<int?> textTemplate = _randomTemplate(random);
      final List<int?> cellTemplate = _randomTemplate(random);
      final List<String> fillers = <String>[
        for (int filler = 0; filler < _largestPieceCount; filler += 1)
          randomWord(random),
      ];
      final Scenario original = _oneStepScenario(
        _fillText(textTemplate, fillers, literals),
        _fillText(cellTemplate, fillers, literals),
      );

      final Scenario varied = varyScenarioLiterals(original, replacements);

      final Scenario expected = _oneStepScenario(
        _fillText(textTemplate, fillers, values),
        _fillText(cellTemplate, fillers, values),
      );
      expect(describeScenario(varied), describeScenario(expected));
    }
  });

  test('test_vary_scenario_literals_property_other_text_is_unchanged', () {
    final Random random = seededRandom(502);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Scenario original = randomScenario(random);
      final Map<String, String> replacements = _randomLiteralMap(
        random,
        least: 0,
      );

      final Scenario varied = varyScenarioLiterals(original, replacements);

      expect(describeScenario(varied), describeScenario(original));
    }
  });

  test('test_vary_scenario_literals_property_refuses_an_empty_literal', () {
    final Random random = seededRandom(503);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Scenario original = randomScenario(random);
      final Map<String, String> replacements = <String, String>{
        '': _randomReplacement(random),
      };

      expect(
        () => varyScenarioLiterals(original, replacements),
        throwsA(isA<EmptyLiteral>()),
      );
    }
  });

  test('test_replace_literals_property_a_swap_twice_gives_the_original', () {
    final Random random = seededRandom(504);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String first = _randomLiteral(random);
      final String second = _randomLiteral(random);
      if (first.contains(second) || second.contains(first)) {
        continue;
      }
      final List<int?> template = _randomTemplate(random);
      final List<String> fillers = <String>[
        for (int filler = 0; filler < _largestPieceCount; filler += 1)
          randomWord(random),
      ];
      final String text = _fillText(template, fillers, <String>[
        first,
        second,
      ]);
      final Scenario original = _oneStepScenario(text, text);
      final Map<String, String> swap = <String, String>{
        first: second,
        second: first,
      };

      final Scenario swappedBack = varyScenarioLiterals(
        varyScenarioLiterals(original, swap),
        swap,
      );

      expect(describeScenario(swappedBack), describeScenario(original));
    }
  });

  test('test_longest_literal_at_start_property_the_longest_literal_wins', () {
    final Random random = seededRandom(505);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String shorter = _randomLiteral(random);
      final String longer = shorter + _randomLiteral(random);
      final String shorterReplacement = _randomReplacement(random);
      final String longerReplacement = _randomReplacement(random);
      final Scenario original = _oneStepScenario(longer, shorter);

      final Scenario varied = varyScenarioLiterals(original, <String, String>{
        shorter: shorterReplacement,
        longer: longerReplacement,
      });

      final Scenario expected = _oneStepScenario(
        longerReplacement,
        shorterReplacement,
      );
      expect(describeScenario(varied), describeScenario(expected));
    }
  });

  test('test_replace_scenario_literals_property_keeps_everything_else', () {
    final Random random = seededRandom(506);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Scenario original = randomScenario(random);
      final String literal = pickOne(random, lowercaseLetters.split(''));
      final String replacement = _randomLiteral(random);

      final Scenario varied = varyScenarioLiterals(original, <String, String>{
        literal: replacement,
      });

      expect(varied.name, original.name);
      expect(varied.tags, original.tags);
      expect(varied.line, original.line);
      expect(varied.steps, hasLength(original.steps.length));
      for (int step = 0; step < original.steps.length; step += 1) {
        final Step originalStep = original.steps[step];
        final Step variedStep = varied.steps[step];
        expect(variedStep.kind, originalStep.kind);
        expect(
          variedStep.text,
          originalStep.text.replaceAll(literal, replacement),
        );
        for (int row = 0; row < originalStep.table.length; row += 1) {
          final List<String> expectedRow = <String>[
            for (final String cell in originalStep.table[row])
              cell.replaceAll(literal, replacement),
          ];
          expect(variedStep.table[row], expectedRow);
        }
      }
    }
  });
}
