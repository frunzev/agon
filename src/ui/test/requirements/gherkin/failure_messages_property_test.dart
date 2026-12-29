import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'literal_variation.dart';
import 'parse_problem.dart';
import 'random_features.dart';
import 'scenario_running.dart';

const List<ParseProblem> _problemsWithoutDetails = <ParseProblem>[
  MissingFeature(),
  ContinuationWithoutStep(),
  OutlineWithoutExamples(),
  ScenarioWithoutSteps(),
  TagsWithoutScenario(),
];

void main() {
  test('test_parse_problem_to_string_property_names_its_details', () {
    final Random random = seededRandom(1001);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String lineText = randomStepText(random);
      final int expected = random.nextInt(propertyIterations);
      final int found = random.nextInt(propertyIterations);

      final String unexpectedMessage = '${UnexpectedLine(text: lineText)}';
      final String unevenMessage =
          '${UnevenTableRow(expected: expected, found: found)}';

      expect(unexpectedMessage, endsWith(lineText));
      expect(unevenMessage, contains('$expected'));
      expect(unevenMessage, contains('$found'));
    }
  });

  test('test_parse_problem_to_string_property_every_kind_reads_apart', () {
    final Set<String> messages = <String>{
      for (final ParseProblem problem in _problemsWithoutDetails) '$problem',
    };

    expect(messages, hasLength(_problemsWithoutDetails.length));
    for (final String message in messages) {
      expect(message.trim(), isNotEmpty);
    }
  });

  test('test_feature_parse_error_to_string_property_starts_with_file_and_'
      'line', () {
    final Random random = seededRandom(1002);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String file = 'requirements/${randomWord(random)}.feature';
      final int line = 1 + random.nextInt(propertyIterations);
      final ParseProblem problem = pickOne(random, _problemsWithoutDetails);

      final String message =
          '${FeatureParseError(file: file, line: line, problem: problem)}';

      expect(message, '$file:$line: $problem');
    }
  });

  test('test_step_failure_to_string_property_names_the_step_text', () {
    final Random random = seededRandom(1003);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String text = randomStepText(random);
      final String reason = randomName(random);

      expect('${UnboundStep(text: text)}', 'unbound step: $text');
      expect('${AmbiguousStep(text: text)}', 'ambiguous step: $text');
      expect(
        '${FailedStep(text: text, message: reason)}',
        'failed step: $text: $reason',
      );
    }
  });

  test('test_failed_scenario_to_string_property_names_the_scenario', () {
    final Random random = seededRandom(1004);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = randomName(random);
      final StepFailure failure = UnboundStep(text: randomStepText(random));

      final String message = '${FailedScenario(name: name, failure: failure)}';

      expect(message, '$name: $failure');
    }
  });

  test('test_tagged_run_failure_to_string_property_names_every_failed_'
      'scenario', () {
    final Random random = seededRandom(1005);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int count = randomCount(random, least: 1, most: 4);
      final List<FailedScenario> failedScenarios = <FailedScenario>[
        for (int index = 0; index < count; index += 1)
          FailedScenario(
            name: 'scenario $index ${randomName(random)}',
            failure: UnboundStep(text: randomStepText(random)),
          ),
      ];
      final String feature = randomName(random);
      final String tag = randomTag(random);

      final String failingMessage =
          '${FailingScenarios(failedScenarios: failedScenarios)}';
      final String untaggedMessage =
          '${NoTaggedScenario(feature: feature, tag: tag)}';

      for (final FailedScenario failed in failedScenarios) {
        expect(failingMessage, contains('$failed'));
      }
      expect(untaggedMessage, 'no scenario of $feature carries the tag $tag');
    }
  });

  test('test_empty_literal_to_string_property_says_what_is_refused', () {
    expect('${const EmptyLiteral()}', 'a literal to vary cannot be empty');
  });
}
