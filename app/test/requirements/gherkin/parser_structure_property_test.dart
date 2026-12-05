import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_model.dart';
import 'parse_problem.dart';
import 'feature_rendering.dart';
import 'random_features.dart';

const int _largestStepCount = 6;
const int _largestTableWidth = 4;
const List<String> _continuationWords = <String>['And', 'But'];
const List<String> _orphanLines = <String>[
  'Given an orphan step',
  '| orphan |',
  'Examples:',
];

String _renderRow(int width) {
  return '        | ${List<String>.filled(width, 'cell').join(' | ')} |';
}

Feature _withoutStepsOf(Feature feature, int chosenIndex) {
  int scenarioIndex = 0;
  final List<Rule> rules = <Rule>[];
  for (final Rule rule in feature.rules) {
    final List<Scenario> scenarios = <Scenario>[];
    for (final Scenario scenario in rule.scenarios) {
      final bool isChosen = scenarioIndex == chosenIndex;
      scenarios.add(
        Scenario(
          name: scenario.name,
          tags: scenario.tags,
          steps: isChosen ? <Step>[] : scenario.steps,
          line: scenario.line,
        ),
      );
      scenarioIndex += 1;
    }
    rules.add(Rule(name: rule.name, scenarios: scenarios));
  }
  return Feature(name: feature.name, rules: rules);
}

void main() {
  test('test_start_examples_property_examples_under_a_plain_scenario_'
      'fail', () {
    final Random random = seededRandom(201);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String rendered = renderScenario(randomScenario(random));
      final String text = 'Feature: F\n  Rule: R\n$rendered      Examples:\n';

      final int line = textLines(text).length;
      expect(problemOf(text), (line, unexpected('Examples:')));
    }
  });

  test('test_add_step_property_and_and_but_take_the_kind_before_them', () {
    final Random random = seededRandom(202);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int stepCount = randomCount(
        random,
        least: 1,
        most: _largestStepCount,
      );
      final List<StepKind> kinds = <StepKind>[
        for (int step = 0; step < stepCount; step += 1)
          pickOne(random, StepKind.values),
      ];
      final List<String> lines = <String>[
        'Feature: F',
        '  Rule: R',
        '    Scenario: S',
      ];
      StepKind? previousKind;
      for (int index = 0; index < kinds.length; index += 1) {
        final StepKind kind = kinds[index];
        final String keyword = previousKind == kind
            ? pickOne(random, _continuationWords)
            : stepKeyword(kind);
        lines.add('      $keyword step $index');
        previousKind = kind;
      }

      final Feature feature = parsed(joinLines(lines));

      final List<Step> steps = feature.rules.single.scenarios.single.steps;
      expect(<StepKind>[for (final Step step in steps) step.kind], kinds);
    }
  });

  test('test_add_table_row_property_a_row_of_another_width_is_refused', () {
    final Random random = seededRandom(203);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int firstWidth = randomCount(
        random,
        least: 1,
        most: _largestTableWidth,
      );
      final int secondWidth = randomCount(
        random,
        least: 1,
        most: _largestTableWidth,
      );
      if (firstWidth == secondWidth) {
        continue;
      }
      final String text =
          'Feature: F\n  Rule: R\n    Scenario: S\n      Given x\n'
          '${_renderRow(firstWidth)}\n${_renderRow(secondWidth)}\n';

      final UnevenTableRow refusal = UnevenTableRow(
        expected: firstWidth,
        found: secondWidth,
      );
      expect(problemOf(text), (6, '$refusal'));
    }
  });

  test('test_close_scenario_property_a_scenario_without_steps_names_its_'
      'line', () {
    final Random random = seededRandom(204);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Feature feature = randomFeature(random);
      final List<Scenario> scenarios = everyScenario(
        parsed(renderFeature(feature)),
      );
      final int chosenIndex = random.nextInt(scenarios.length);
      final int chosenLine = scenarios[chosenIndex].line;

      final String emptied = renderFeature(
        _withoutStepsOf(feature, chosenIndex),
      );

      expect(problemOf(emptied), (
        chosenLine,
        '${const ScenarioWithoutSteps()}',
      ));
    }
  });

  test('test_finish_property_trailing_tags_are_refused', () {
    final Random random = seededRandom(205);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String rendered = renderFeature(randomFeature(random));
      final String text = '$rendered    ${randomTag(random)}\n';

      final int line = textLines(text).length;
      expect(problemOf(text), (line, '${const TagsWithoutScenario()}'));
    }
  });

  test('test_finish_property_blank_text_has_no_feature', () {
    final Random random = seededRandom(206);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int lineCount = random.nextInt(5);
      final String text = <String>[
        for (int line = 0; line < lineCount; line += 1)
          randomCharacters(random, ' \t', least: 0, most: 4),
      ].join('\n');

      expect(problemOf(text), (1, '${const MissingFeature()}'));
    }
  });

  test('test_open_scenario_at_property_steps_and_rows_need_a_scenario', () {
    final Random random = seededRandom(207);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String rendered = renderFeature(randomFeature(random));
      final String orphanLine = pickOne(random, _orphanLines);
      final String text = '$rendered\n  Rule: R\n    $orphanLine\n';

      final int line = textLines(text).length;
      expect(problemOf(text), (line, unexpected(orphanLine)));
    }
  });

  test('test_open_scenario_close_property_an_outline_needs_example_rows', () {
    final Random random = seededRandom(208);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Scenario scenario = randomScenario(random);
      final String rendered = renderScenario(scenario)
          .replaceFirst('Scenario:', 'Scenario Outline:');
      final String examples = random.nextBool()
          ? '      Examples:\n        | ${randomWord(random)} |\n'
          : '';
      final String text = 'Feature: F\n  Rule: R\n$rendered$examples';
      final int outlineLine = scenario.tags.isEmpty ? 4 : 5;

      final String refusal = '${const OutlineWithoutExamples()}';
      expect(problemOf(text), (outlineLine, refusal));
    }
  });

  test('test_text_after_property_keyword_names_are_trimmed', () {
    final Random random = seededRandom(209);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String featureName = randomName(random);
      final String ruleName = randomName(random);
      final String scenarioName = randomName(random);
      final String spacing = randomCharacters(
        random,
        ' \t',
        least: 0,
        most: 3,
      );
      final String text =
          'Feature:$spacing$featureName$spacing\n'
          '  Rule:$spacing$ruleName$spacing\n'
          '    Scenario:$spacing$scenarioName$spacing\n'
          '      Given x$spacing\n';

      final Feature feature = parsed(text);

      expect(feature.name, featureName);
      expect(feature.rules.single.name, ruleName);
      final Scenario scenario = feature.rules.single.scenarios.single;
      expect(scenario.name, scenarioName);
      expect(scenario.steps.single.text, 'x');
    }
  });
}
