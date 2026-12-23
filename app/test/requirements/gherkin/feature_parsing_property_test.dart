import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_model.dart';
import 'feature_parsing.dart';
import 'feature_rendering.dart';
import 'parse_problem.dart';
import 'random_features.dart';

const String _blanks = ' \t';
const String _descriptionCharacters = 'abcdefghijklmnopqrstuvwxyz ,.';
const int _largestBlankLength = 3;
const int _largestIndentation = 4;
const int _indentationCount = 7;
const int _largestInsertedLineCount = 4;

String _randomBlank(Random random) {
  return randomCharacters(
    random,
    _blanks,
    least: 0,
    most: _largestBlankLength,
  );
}

String _randomWords(Random random) {
  final int wordCount = randomCount(random, least: 1, most: 4);
  return <String>[for (int i = 0; i < wordCount; i += 1) randomWord(random)]
      .join(' ');
}

void _expectSameFeature(Feature parsedFeature, Feature generatedFeature) {
  expect(
    describeWithoutLines(parsedFeature),
    describeWithoutLines(generatedFeature),
  );
}

void main() {
  test('test_parse_feature_property_round_trips_rendered_features', () {
    final Random random = seededRandom(101);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Feature feature = randomFeature(random);

      _expectSameFeature(parsed(renderFeature(feature)), feature);
    }
  });

  test('test_parse_feature_property_every_error_names_the_file_label', () {
    final Random random = seededRandom(102);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String fileLabel = 'requirements/${randomWord(random)}.feature';
      final String text = 'Feature: F\n  Rule: R\n  ${_randomWords(random)}\n';

      expect(
        () => parseFeature(text, fileLabel: fileLabel),
        throwsA(
          isA<FeatureParseError>()
              .having(
                (FeatureParseError error) => error.file,
                'file',
                fileLabel,
              )
              .having((FeatureParseError error) => error.line, 'line', 3),
        ),
      );
    }
  });

  test('test_read_line_property_blank_lines_anywhere_change_nothing', () {
    final Random random = seededRandom(103);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Feature feature = randomFeature(random);
      final List<String> lines = textLines(renderFeature(feature));
      final int blankCount = random.nextInt(_largestInsertedLineCount + 1);
      for (int blank = 0; blank < blankCount; blank += 1) {
        lines.insert(random.nextInt(lines.length + 1), _randomBlank(random));
      }

      _expectSameFeature(parsed(joinLines(lines)), feature);
    }
  });

  test('test_classify_line_property_indentation_changes_nothing', () {
    final Random random = seededRandom(104);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Feature feature = randomFeature(random);
      final List<String> indentations = <String>[
        for (int index = 0; index < _indentationCount; index += 1)
          randomCharacters(
            random,
            _blanks,
            least: 0,
            most: _largestIndentation,
          ),
      ];
      final List<String> lines = textLines(renderFeature(feature));
      final List<String> indentedLines = <String>[];
      for (int index = 0; index < lines.length; index += 1) {
        final String indentation = indentations[index % _indentationCount];
        final String trimmed = lines[index].trim();
        indentedLines.add('$indentation$trimmed$indentation');
      }

      _expectSameFeature(parsed(joinLines(indentedLines)), feature);
    }
  });

  test(
    'test_split_table_row_property_spacing_around_cells_changes_nothing',
    () {
      final Random random = seededRandom(105);
      for (int i = 0; i < propertyIterations; i += 1) {
        final int cellCount = randomCount(random, least: 1, most: 3);
        final List<String> cells = <String>[
          for (int cell = 0; cell < cellCount; cell += 1) randomCell(random),
        ];
        final String spacing = _randomBlank(random);
        final String separator = '$spacing|$spacing';
        final String row = '|$spacing${cells.join(separator)}$spacing|';
        final String text =
            'Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n$row\n';

        final Feature feature = parsed(text);

        final Scenario scenario = feature.rules.single.scenarios.single;
        expect(scenario.steps.single.table, <List<String>>[cells]);
      }
    },
  );

  test('test_split_tags_property_tags_keep_their_order', () {
    final Random random = seededRandom(106);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int tagCount = randomCount(random, least: 1, most: 4);
      final List<String> tags = <String>[
        for (int tag = 0; tag < tagCount; tag += 1) randomTag(random),
      ];
      final String spacing = randomCharacters(
        random,
        _blanks,
        least: 1,
        most: 3,
      );
      final String text =
          'Feature: F\n  Rule: R\n    ${tags.join(spacing)}\n'
          '    Scenario: S\n      Given x\n';

      final Feature feature = parsed(text);

      expect(feature.rules.single.scenarios.single.tags, tags);
    }
  });

  test('test_collect_tags_property_tags_on_several_lines_join_in_order', () {
    final Random random = seededRandom(107);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> lines = <String>['Feature: F', '  Rule: R'];
      final List<String> expectedTags = <String>[];
      final int tagLineCount = randomCount(random, least: 1, most: 3);
      for (int tagLine = 0; tagLine < tagLineCount; tagLine += 1) {
        final int tagCount = randomCount(random, least: 1, most: 2);
        final List<String> tags = <String>[
          for (int tag = 0; tag < tagCount; tag += 1) randomTag(random),
        ];
        lines.add('    ${tags.join(' ')}');
        expectedTags.addAll(tags);
      }
      lines.addAll(<String>['    Scenario: S', '      Given x']);

      final Feature feature = parsed(joinLines(lines));

      expect(feature.rules.single.scenarios.single.tags, expectedTags);
    }
  });

  test('test_refuse_dangling_tags_property_tags_before_a_rule_name_their_'
      'line', () {
    final Random random = seededRandom(108);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> lines = textLines(
        renderFeature(randomFeature(random)),
      );
      final int tagIndex = pickOne(
        random,
        positionsStartingWith(lines, 'Rule:'),
      );
      lines.insert(tagIndex, '  ${randomTag(random)}');

      final (int, String)? problem = problemOf(joinLines(lines));

      expect(problem, (tagIndex + 1, '${const TagsWithoutScenario()}'));
    }
  });

  test('test_start_feature_property_a_second_feature_line_is_refused', () {
    final Random random = seededRandom(109);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> lines = textLines(
        renderFeature(randomFeature(random)),
      );
      final int index = pickOne(
        random,
        insertionPointsAfterTheFeatureLine(lines),
      );
      final String featureLine = 'Feature: ${randomName(random)}';
      lines.insert(index, featureLine);

      expect(problemOf(joinLines(lines)), (
        index + 1,
        unexpected(featureLine),
      ));
    }
  });

  test('test_start_rule_property_rule_names_keep_their_order', () {
    final Random random = seededRandom(110);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Feature feature = randomFeature(random);

      final Feature parsedFeature = parsed(renderFeature(feature));

      expect(
        <String>[for (final Rule rule in parsedFeature.rules) rule.name],
        <String>[for (final Rule rule in feature.rules) rule.name],
      );
    }
  });

  test('test_start_rule_property_a_rule_before_the_feature_is_refused', () {
    final Random random = seededRandom(111);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String ruleLine = 'Rule: ${randomName(random)}';
      final String rendered = renderFeature(randomFeature(random));

      expect(problemOf('$ruleLine\n$rendered'), (1, unexpected(ruleLine)));
    }
  });

  test('test_start_scenario_property_line_points_at_the_scenario_keyword', () {
    final Random random = seededRandom(112);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String text = renderFeature(randomFeature(random));
      final List<String> lines = textLines(text);

      for (final Scenario scenario in everyScenario(parsed(text))) {
        final String scenarioLine = lines[scenario.line - 1].trim();
        expect(scenarioLine, 'Scenario: ${scenario.name}');
      }
    }
  });

  test('test_accept_description_property_description_lines_change_'
      'nothing', () {
    final Random random = seededRandom(113);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Feature feature = randomFeature(random);
      final List<String> lines = textLines(renderFeature(feature));
      final int descriptionCount = random.nextInt(_largestInsertedLineCount);
      for (int line = 0; line < descriptionCount; line += 1) {
        final String description =
            randomWord(random) +
            randomCharacters(
              random,
              _descriptionCharacters,
              least: 0,
              most: 30,
            );
        lines.insert(1, '  $description');
      }

      _expectSameFeature(parsed(joinLines(lines)), feature);
    }
  });

  test('test_unexpected_line_property_names_the_offending_text', () {
    final Random random = seededRandom(114);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String rendered = renderFeature(randomFeature(random));
      final String words = _randomWords(random);
      final String indentation = randomCharacters(
        random,
        _blanks,
        least: 0,
        most: _largestIndentation,
      );
      final String text = '$rendered$indentation$words\n';

      expect(problemOf(text), (textLines(text).length, unexpected(words)));
    }
  });
}
