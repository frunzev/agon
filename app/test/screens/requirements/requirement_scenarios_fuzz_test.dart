import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/requirements/requirement_scenarios.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/arbitrary_json.dart';
import '../../support/random_inputs.dart';
import 'support/random_requirements.dart';

const int _fuzzIterations = 1000;
const int _largestLineCount = 14;
const int _largestIndent = 5;
const String _feature = 'fuzz.feature';
const List<String> _lineStarts = <String>[
  '',
  '@tag',
  'Rule: a rule',
  'Rule:',
  'Feature: a feature',
  'Background:',
  'Given a step',
  'Scenarios:',
  '| a | b |',
  '"""',
  '\t',
];

String _randomLine(Random random) {
  final String start = pickOne(random, <String>[
    ..._lineStarts,
    for (final String keyword in scenarioKeywords) '$keyword:',
    randomText(random),
  ]);
  return '${' ' * random.nextInt(_largestIndent)}$start';
}

String _randomFeatureText(Random random) {
  return <String>[
    for (int i = 0; i < random.nextInt(_largestLineCount); i += 1)
      _randomLine(random),
  ].join(pickOne(random, <String>['\n', '\r\n']));
}

bool _isScenarioLine(String line) {
  return scenarioKeywords.any(
    (String keyword) => line.trimLeft().startsWith('$keyword:'),
  );
}

void main() {
  test('test_parse_requirement_scenarios_property_reads_any_text', () {
    final Random random = seededRandom(731101);

    for (int i = 0; i < _fuzzIterations; i += 1) {
      final String text = _randomFeatureText(random);
      final List<String> scenarioLines = <String>[
        for (final String line in const LineSplitter().convert(text))
          if (_isScenarioLine(line)) line.trim(),
      ];

      final List<RequirementScenario> scenarios = parseRequirementScenarios(
        feature: _feature,
        text: text,
      );

      expect(<String>[
        for (final RequirementScenario scenario in scenarios) scenario.name,
      ], scenarioLines);
      for (final RequirementScenario scenario in scenarios) {
        expect(scenario.name, startsWith(scenario.keyword));
        expect(scenario.name, endsWith(scenario.title));
        expect(scenario.steps, scenario.steps.trimRight());
        expect(scenario.steps.split('\n').any(_isScenarioLine), isFalse);
      }
      expect(scenarios.clear, throwsUnsupportedError);
    }
  });

  test('test_parse_requirement_scenarios_property_reads_what_was_written', () {
    final Random random = seededRandom(731102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RequirementSample> samples = randomRequirementSamples(random);
      final String feature = samples.first.scenario.feature;
      final List<RequirementSample> written = <RequirementSample>[
        for (final RequirementSample sample in samples)
          if (sample.scenario.feature == feature) sample,
      ];

      final List<RequirementScenario> scenarios = parseRequirementScenarios(
        feature: feature,
        text: writeFeatureText(written),
      );

      expect(scenarios.length, written.length);
      for (int j = 0; j < written.length; j += 1) {
        expect(scenarios[j].name, written[j].scenario.name);
        expect(scenarios[j].rule, written[j].scenario.rule);
        expect(scenarios[j].steps, written[j].scenario.steps);
      }
    }
  });

  test('test_parse_agent_findings_property_any_json_gives_only_counts', () {
    final Random random = seededRandom(731103);

    for (int i = 0; i < _fuzzIterations; i += 1) {
      final Object? written = jsonDecode(
        writeMetadata(randomRequirementSamples(random)),
      );
      final Object? metadata = random.nextBool()
          ? mutateJson(random, written)
          : randomArbitraryJson(random);

      final AgentFindingsByScenario findings = parseAgentFindings(
        jsonEncode(metadata),
      );

      for (final Map<String, AgentFindings> scenarios in findings.values) {
        for (final AgentFindings scenarioFindings in scenarios.values) {
          expect(scenarioFindings.checks, greaterThanOrEqualTo(0));
          expect(scenarioFindings.tests, greaterThanOrEqualTo(0));
        }
      }
    }
  });

  test('test_parse_agent_findings_property_broken_json_is_refused', () {
    final Random random = seededRandom(731104);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String metadata = writeMetadata(randomRequirementSamples(random));
      final String cutMetadata = metadata.substring(
        0,
        random.nextInt(metadata.length),
      );

      expect(
        () => parseAgentFindings(cutMetadata),
        throwsA(isA<PeopleFacingRefusal>()),
      );
    }
  });
}
