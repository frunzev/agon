import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_model.dart';
import 'feature_rendering.dart';
import 'parse_problem.dart';
import 'random_features.dart';

const String _valueCharacters = 'abcdefghijklmnopqrstuvwxyz0123456789';
const int _largestHeaderCount = 3;
const int _largestRowCount = 4;
const int _largestStepCount = 3;
const int _largestPieceCount = 4;
const int _outlineLine = 4;

const String _jobOutline = '''
Feature: Jobs
  Rule: A job repeats
    @server
    Scenario Outline: A job starts at each time
      Given the job repeating <schedule>
        | schedule   | time   |
        | <schedule> | <next> |
      Then a run starts at <next>

      Examples:
        | schedule   | next  |
        | every hour | 10:15 |
        | every day  | 02:00 |
''';

sealed class _TemplatePiece {
  const _TemplatePiece();
}

final class _WordPiece extends _TemplatePiece {
  const _WordPiece(this.word);

  final String word;
}

final class _PlaceholderPiece extends _TemplatePiece {
  const _PlaceholderPiece(this.index);

  final int index;
}

final class _OutlineSample {
  const _OutlineSample({
    required this.name,
    required this.tag,
    required this.headers,
    required this.rows,
    required this.stepTemplates,
    required this.tableTemplate,
  });

  final String name;
  final String tag;
  final List<String> headers;
  final List<List<String>> rows;
  final List<List<_TemplatePiece>> stepTemplates;
  final List<_TemplatePiece> tableTemplate;
}

List<_TemplatePiece> _randomTemplate(Random random, int headerCount) {
  final int pieceCount = randomCount(
    random,
    least: 1,
    most: _largestPieceCount,
  );
  final List<_TemplatePiece> template = <_TemplatePiece>[];
  for (int i = 0; i < pieceCount; i += 1) {
    final bool isWord = random.nextBool();
    template.add(
      isWord
          ? _WordPiece(randomWord(random))
          : _PlaceholderPiece(random.nextInt(headerCount)),
    );
  }
  return template;
}

String _randomValue(Random random) {
  final int wordCount = random.nextInt(3);
  return <String>[
    for (int i = 0; i < wordCount; i += 1)
      randomCharacters(random, _valueCharacters, least: 1, most: 4),
  ].join(' ');
}

_OutlineSample _randomOutlineSample(Random random) {
  final int wantedHeaderCount = randomCount(
    random,
    least: 1,
    most: _largestHeaderCount,
  );
  final List<String> headers = <String>{
    for (int i = 0; i < wantedHeaderCount; i += 1) randomWord(random),
  }.toList();
  final int rowCount = randomCount(random, least: 1, most: _largestRowCount);
  final int stepCount = randomCount(random, least: 1, most: _largestStepCount);
  return _OutlineSample(
    name: randomName(random),
    tag: randomTag(random),
    headers: headers,
    rows: <List<String>>[
      for (int row = 0; row < rowCount; row += 1)
        <String>[for (final String _ in headers) _randomValue(random)],
    ],
    stepTemplates: <List<_TemplatePiece>>[
      for (int step = 0; step < stepCount; step += 1)
        _randomTemplate(random, headers.length),
    ],
    tableTemplate: _randomTemplate(random, headers.length),
  );
}

List<String> _fillTemplate(List<_TemplatePiece> pieces, List<String> values) {
  final List<String> filled = <String>[];
  for (final _TemplatePiece piece in pieces) {
    switch (piece) {
      case _WordPiece(:final String word):
        filled.add(word);
      case _PlaceholderPiece(:final int index):
        filled.add(values[index]);
    }
  }
  return filled;
}

String _renderOutline(_OutlineSample sample) {
  final List<String> placeholders = <String>[
    for (final String header in sample.headers) '<$header>',
  ];
  final List<String> lines = <String>[
    'Feature: F',
    '  Rule: R',
    '    ${sample.tag}',
    '    Scenario Outline: ${sample.name}',
  ];
  for (int index = 0; index < sample.stepTemplates.length; index += 1) {
    final List<_TemplatePiece> template = sample.stepTemplates[index];
    lines.add(
      '      Given ${_fillTemplate(template, placeholders).join(' ')}',
    );
    if (index == 0) {
      final List<String> cells = _fillTemplate(
        sample.tableTemplate,
        placeholders,
      );
      lines.add('        | ${cells.join(' | ')} |');
    }
  }
  lines.addAll(<String>[
    '',
    '      Examples:',
    '        | ${sample.headers.join(' | ')} |',
    for (final List<String> row in sample.rows)
      '        | ${row.join(' | ')} |',
  ]);
  return joinLines(lines);
}

List<Scenario> _expandedScenarios(_OutlineSample sample) {
  return everyScenario(parsed(_renderOutline(sample)));
}

typedef _ExpandedOutline = ({_OutlineSample sample, List<Scenario> scenarios});

_ExpandedOutline _expandRandomOutline(Random random) {
  final _OutlineSample sample = _randomOutlineSample(random);
  final List<Scenario> scenarios = _expandedScenarios(sample);
  return (sample: sample, scenarios: scenarios);
}

typedef _ExpandedRow = ({Scenario scenario, List<String> values});

List<_ExpandedRow> _pairScenariosWithRows(_ExpandedOutline expanded) {
  final List<_ExpandedRow> rows = <_ExpandedRow>[];
  for (int index = 0; index < expanded.scenarios.length; index += 1) {
    rows.add((
      scenario: expanded.scenarios[index],
      values: expanded.sample.rows[index],
    ));
  }
  return rows;
}

void main() {
  test('an outline expands into one scenario per example row', () {
    final List<Scenario> scenarios = everyScenario(parsed(_jobOutline));

    expect(scenarios, hasLength(2));
    expect(scenarios[0].name, 'A job starts at each time (every hour, 10:15)');
    expect(scenarios[1].name, 'A job starts at each time (every day, 02:00)');
    expect(scenarios[1].tags, <String>['@server']);
    expect(scenarios[1].line, _outlineLine);
    expect(scenarios[1].steps[0].kind, StepKind.given);
    expect(scenarios[1].steps[0].text, 'the job repeating every day');
    expect(scenarios[1].steps[0].table[1], <String>['every day', '02:00']);
    expect(scenarios[1].steps[1].text, 'a run starts at 02:00');
  });

  test('an outline without example rows is refused', () {
    const String text =
        'Feature: F\n  Rule: R\n    Scenario Outline: S\n      '
        'Given <a>\n      Examples:\n        | a |\n';

    expect(problemOf(text), (3, '${const OutlineWithoutExamples()}'));
  });

  test('an example row of another width is refused', () {
    const String text =
        'Feature: F\n  Rule: R\n    Scenario Outline: S\n      '
        'Given <a>\n      Examples:\n        | a |\n        | 1 | 2 |\n';

    const UnevenTableRow refusal = UnevenTableRow(expected: 1, found: 2);
    expect(problemOf(text), (7, '$refusal'));
  });

  test('test_expand_outline_property_one_scenario_per_example_row', () {
    final Random random = seededRandom(301);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _ExpandedOutline expanded = _expandRandomOutline(random);

      expect(expanded.scenarios, hasLength(expanded.sample.rows.length));
      for (final Scenario scenario in expanded.scenarios) {
        expect(scenario.tags, <String>[expanded.sample.tag]);
        expect(scenario.line, _outlineLine);
      }
    }
  });

  test('test_expand_outline_property_names_end_with_the_row_values', () {
    final Random random = seededRandom(302);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _ExpandedOutline expanded = _expandRandomOutline(random);

      for (final _ExpandedRow row in _pairScenariosWithRows(expanded)) {
        final String rowValues = row.values.join(', ');
        expect(row.scenario.name, '${expanded.sample.name} ($rowValues)');
      }
    }
  });

  test('test_expand_outline_property_step_texts_take_the_row_values', () {
    final Random random = seededRandom(303);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _ExpandedOutline expanded = _expandRandomOutline(random);

      for (final _ExpandedRow row in _pairScenariosWithRows(expanded)) {
        final List<Step> steps = row.scenario.steps;
        for (int step = 0; step < steps.length; step += 1) {
          final List<_TemplatePiece> template =
              expanded.sample.stepTemplates[step];
          final String expected = _fillTemplate(
            template,
            row.values,
          ).join(' ');
          expect(steps[step].text, expected);
          for (final String header in expanded.sample.headers) {
            expect(steps[step].text.contains('<$header>'), isFalse);
          }
        }
      }
    }
  });

  test('test_expand_outline_property_table_cells_take_the_row_values', () {
    final Random random = seededRandom(304);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _ExpandedOutline expanded = _expandRandomOutline(random);

      for (final _ExpandedRow row in _pairScenariosWithRows(expanded)) {
        final List<String> expected = _fillTemplate(
          expanded.sample.tableTemplate,
          row.values,
        );
        expect(row.scenario.steps[0].table, <List<String>>[expected]);
      }
    }
  });
}
