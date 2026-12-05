import 'package:flutter_test/flutter_test.dart';

import 'feature_model.dart';
import 'feature_parsing.dart';
import 'parse_problem.dart';
import 'feature_rendering.dart';

const String _sampleFeature = '''
Feature: Runners
  A user pairs runners.

  Rule: A user can connect many runners

    @server @runner
    Scenario: Pairing another runner keeps the paired ones
      Given the runner "office-pc" is paired
      When the user pairs the runner "home-pc"
      Then the paired runners are:
        | runner    |
        | office-pc |
        | home-pc   |
      And nothing else is paired
      But the old runner stays
''';

void main() {
  test('a feature parses into rules, scenarios, steps and tables', () {
    final Feature feature = parsed(_sampleFeature);

    final Scenario scenario = feature.rules.single.scenarios.single;
    expect(feature.name, 'Runners');
    expect(feature.rules.single.name, 'A user can connect many runners');
    expect(scenario.name, 'Pairing another runner keeps the paired ones');
    expect(scenario.tags, <String>['@server', '@runner']);
    expect(scenario.line, 7);
    expect(describeSteps(scenario.steps), <Object>[
      <Object>['given', 'the runner "office-pc" is paired', <Object>[]],
      <Object>['when', 'the user pairs the runner "home-pc"', <Object>[]],
      <Object>[
        'then',
        'the paired runners are:',
        <Object>[
          <String>['runner'],
          <String>['office-pc'],
          <String>['home-pc'],
        ],
      ],
      <Object>['then', 'nothing else is paired', <Object>[]],
      <Object>['then', 'the old runner stays', <Object>[]],
    ]);
  });

  test('tags on several lines all reach the scenario', () {
    const String text =
        'Feature: F\n  Rule: R\n    @a\n    @b @c\n\n    '
        'Scenario: S\n      Given x\n';

    final Feature feature = parsed(text);

    final List<String> tags = feature.rules.single.scenarios.single.tags;
    expect(tags, <String>['@a', '@b', '@c']);
  });

  test('an empty text has no feature', () {
    expect(problemOf(''), (1, '${const MissingFeature()}'));
    expect(problemOf('\n  \n'), (1, '${const MissingFeature()}'));
  });

  test('a step outside a scenario is refused', () {
    const String text = 'Feature: F\n  Rule: R\n    Given x\n';

    expect(problemOf(text), (3, unexpected('Given x')));
  });

  test('a scenario outside a rule is refused', () {
    const String text = 'Feature: F\n  Scenario: S\n    Given x\n';

    expect(problemOf(text), (2, unexpected('Scenario: S')));
  });

  test('a rule before the feature is refused', () {
    expect(problemOf('Rule: R\n'), (1, unexpected('Rule: R')));
  });

  test('a second feature line is refused', () {
    const String text = 'Feature: F\nFeature: G\n';

    expect(problemOf(text), (2, unexpected('Feature: G')));
  });

  test('a description line after a rule is refused', () {
    const String text = 'Feature: F\n  Rule: R\n  some words\n';

    expect(problemOf(text), (3, unexpected('some words')));
  });

  test('And as the first step is refused', () {
    const String text =
        'Feature: F\n  Rule: R\n    Scenario: S\n      And x\n';

    expect(problemOf(text), (4, '${const ContinuationWithoutStep()}'));
  });

  test('a table row of another width is refused', () {
    const String text =
        'Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n'
        '| a | b |\n| c |\n';

    const UnevenTableRow refusal = UnevenTableRow(expected: 2, found: 1);
    expect(problemOf(text), (6, '$refusal'));
  });

  test('a table row outside a step is refused', () {
    const String text =
        'Feature: F\n  Rule: R\n    Scenario: S\n      | a |\n';

    expect(problemOf(text), (4, unexpected('| a |')));
  });

  test('a scenario without steps is refused', () {
    const String text = 'Feature: F\n  Rule: R\n    Scenario: S\n  Rule: T\n';

    expect(problemOf(text), (3, '${const ScenarioWithoutSteps()}'));
  });

  test('tags before a rule are refused', () {
    const String text = 'Feature: F\n  @a\n  Rule: R\n';

    expect(problemOf(text), (2, '${const TagsWithoutScenario()}'));
  });

  test('tags at the end are refused', () {
    const String text =
        'Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n    @a\n';

    expect(problemOf(text), (5, '${const TagsWithoutScenario()}'));
  });

  test('examples under a plain scenario are refused', () {
    const String text =
        'Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n'
        'Examples:\n';

    expect(problemOf(text), (5, unexpected('Examples:')));
  });

  test('the error names the file and the line', () {
    const String text = 'Feature: F\n  Rule: R\n  nonsense line here\n';

    expect(
      () => parseFeature(text, fileLabel: 'requirements/sample.feature'),
      throwsA(
        isA<FeatureParseError>().having(
          (FeatureParseError error) => '$error',
          'message',
          'requirements/sample.feature:3: unexpected line: '
              'nonsense line here',
        ),
      ),
    );
  });
}
