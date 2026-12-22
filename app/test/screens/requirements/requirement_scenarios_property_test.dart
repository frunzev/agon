import 'dart:convert';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';

import '../../support/random_inputs.dart';

const String _feature = 'shop.feature';
const List<String> _keywords = <String>[
  'Scenario',
  'Scenario Outline',
  'Example',
];
const List<String> _stepWords = <String>['Given', 'When', 'Then', 'And'];

final class _PlannedScenario {
  const _PlannedScenario({
    required this.keyword,
    required this.title,
    required this.rule,
    required this.tags,
    required this.steps,
  });

  final String keyword;
  final String title;
  final String rule;
  final List<String> tags;
  final List<String> steps;

  String get name => '$keyword: $title';
}

String _randomWord(Random random) {
  const String letters = 'abcdefghij';
  final int length = 1 + random.nextInt(6);
  return String.fromCharCodes(<int>[
    for (int i = 0; i < length; i += 1)
      letters.codeUnitAt(random.nextInt(letters.length)),
  ]);
}

List<_PlannedScenario> _planScenarios(Random random) {
  final List<_PlannedScenario> planned = <_PlannedScenario>[];
  String rule = '';
  final int count = random.nextInt(6);
  for (int i = 0; i < count; i += 1) {
    if (random.nextInt(3) == 0) {
      rule = 'rule ${_randomWord(random)}';
    }
    planned.add(
      _PlannedScenario(
        keyword: _keywords[random.nextInt(_keywords.length)],
        title: '${_randomWord(random)} $i',
        rule: rule,
        tags: <String>[
          for (int t = 0; t < random.nextInt(3); t += 1)
            '@${_randomWord(random)}',
        ],
        steps: <String>[
          for (int s = 0; s < 1 + random.nextInt(3); s += 1)
            '${_stepWords[random.nextInt(_stepWords.length)]} '
                    '${_randomWord(random)}'
                .trim(),
        ],
      ),
    );
  }
  return planned;
}

String _writeFeature(List<_PlannedScenario> planned) {
  final StringBuffer text = StringBuffer('Feature: shop\n\n');
  String rule = '';
  for (final _PlannedScenario scenario in planned) {
    if (scenario.rule != rule) {
      rule = scenario.rule;
      text.write('  Rule: $rule\n\n');
    }
    if (scenario.tags.isNotEmpty) {
      text.write('    ${scenario.tags.join(' ')}\n');
    }
    text.write('    ${scenario.name}\n');
    for (final String step in scenario.steps) {
      text.write('      $step\n');
    }
    text.write('\n');
  }
  return text.toString();
}

void main() {
  test('test_parse_requirement_scenarios_property_reads_every_scenario', () {
    final Random random = seededRandom(11);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<_PlannedScenario> planned = _planScenarios(random);

      final List<RequirementScenario> parsed = parseRequirementScenarios(
        feature: _feature,
        text: _writeFeature(planned),
      );

      expect(parsed.length, planned.length);
      for (int k = 0; k < planned.length; k += 1) {
        expect(parsed[k].feature, _feature);
        expect(parsed[k].name, planned[k].name);
        expect(parsed[k].keyword, '${planned[k].keyword}:');
        expect(parsed[k].title, planned[k].title);
        expect(parsed[k].rule, planned[k].rule);
        expect(parsed[k].tags, planned[k].tags);
        expect(parsed[k].steps, planned[k].steps.join('\n'));
      }
    }
  });

  test('test_parse_agent_findings_property_reads_counts_of_each_scenario', () {
    final Random random = seededRandom(12);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int checks = random.nextInt(5) - 1;
      final int tests = random.nextInt(5) - 1;
      final String scenario = 'Scenario: ${randomText(random)}';
      final String metadata = jsonEncode(<String, Object?>{
        _feature: <String, Object?>{
          scenario: <String, Object?>{
            'checks': checks,
            'tests': tests,
            'approved': true,
          },
        },
      });

      final AgentFindings findings = parseAgentFindings(
        metadata,
      )[_feature]![scenario]!;

      expect(findings.checks, max(checks, 0));
      expect(findings.tests, max(tests, 0));
    }
  });

  test('test_parse_agent_findings_property_ignores_values_of_wrong_shape', () {
    final Random random = seededRandom(13);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Object? oddValue = pickOne<Object?>(random, <Object?>[
        null,
        'many',
        <Object?>[1, 2],
        2.5,
      ]);
      final String metadata = jsonEncode(<String, Object?>{
        _feature: <String, Object?>{
          'Scenario: a': <String, Object?>{'checks': oddValue},
          'Scenario: b': oddValue,
        },
      });

      final AgentFindingsByScenario findings = parseAgentFindings(metadata);

      expect(findings[_feature]?['Scenario: a']?.checks, 0);
      expect(findings[_feature]?['Scenario: b'], isNull);
    }
  });
}
