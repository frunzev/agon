import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';

import '../../../../support/fakes.dart';
import '../../../../support/random_inputs.dart';

const String metadataPath = 'requirements/metadata.json';
const int _largestFeatureCount = 3;
const int _largestScenarioCount = 3;
const int _largestStepCount = 3;
const int _largestTagCount = 3;
const int _largestFindingCount = 4;
const int _fileSize = 100;
const List<String> scenarioKeywords = <String>[
  'Scenario',
  'Scenario Outline',
  'Example',
  'Scenario Template',
];
const List<String> _words = <String>['login', 'push', 'agent', 'phone', 'run'];
const List<String> _stepWords = <String>['Given', 'When', 'Then', 'And'];

final class RequirementSample {
  const RequirementSample({
    required this.scenario,
    required this.tags,
    required this.findings,
  });

  final RequirementScenario scenario;
  final List<String> tags;
  final AgentFindings findings;
}

String _randomWords(Random random) {
  return '${pickOne(random, _words)} ${pickOne(random, _words)}';
}

String _randomSteps(Random random) {
  final int count = random.nextInt(_largestStepCount + 1);
  return <String>[
    for (int i = 0; i < count; i += 1)
      '${pickOne(random, _stepWords)} ${_randomWords(random)}',
  ].join('\n');
}

AgentFindings randomAgentFindings(Random random) {
  return AgentFindings(
    checks: random.nextInt(_largestFindingCount),
    tests: random.nextInt(_largestFindingCount),
  );
}

String randomFeaturePath(Random random, String name) {
  return random.nextBool()
      ? 'requirements/$name.feature'
      : 'src/modules/${pickOne(random, _words)}/features/$name/$name.feature';
}

RequirementScenario randomScenario(Random random, {required int number}) {
  return RequirementScenario(
    path: randomFeaturePath(
      random,
      'feature${random.nextInt(_largestFeatureCount)}',
    ),
    name: '${pickOne(random, scenarioKeywords)}: case $number',
    rule: random.nextBool() ? '' : _randomWords(random),
    steps: _randomSteps(random),
  );
}

List<RequirementSample> randomRequirementSamples(Random random) {
  final List<RequirementSample> samples = <RequirementSample>[];
  final int featureCount = 1 + random.nextInt(_largestFeatureCount);
  for (int i = 0; i < featureCount; i += 1) {
    String rule = '';
    final String path = randomFeaturePath(random, 'feature$i');
    final int scenarioCount = 1 + random.nextInt(_largestScenarioCount);
    for (int j = 0; j < scenarioCount; j += 1) {
      if (random.nextBool()) {
        rule = 'rule $i$j ${_randomWords(random)}';
      }
      samples.add(
        RequirementSample(
          scenario: RequirementScenario(
            path: path,
            name: '${pickOne(random, scenarioKeywords)}: case $i$j',
            rule: rule,
            steps: _randomSteps(random),
          ),
          tags: <String>[
            for (int k = 0; k < random.nextInt(_largestTagCount); k += 1)
              '@${pickOne(random, _words)}',
          ],
          findings: randomAgentFindings(random),
        ),
      );
    }
  }
  return List<RequirementSample>.unmodifiable(samples);
}

List<RequirementScenario> listScenarios(List<RequirementSample> samples) {
  return <RequirementScenario>[
    for (final RequirementSample sample in samples) sample.scenario,
  ];
}

Set<String> _listPaths(List<RequirementSample> samples) {
  return <String>{
    for (final RequirementSample sample in samples) sample.scenario.path,
  };
}

Set<String> listFeatures(List<RequirementSample> samples) {
  return <String>{
    for (final RequirementSample sample in samples) sample.scenario.feature,
  };
}

String writeFeatureText(List<RequirementSample> samples) {
  final StringBuffer text = StringBuffer('Feature: written\n\n');
  String rule = '';
  for (final RequirementSample sample in samples) {
    final RequirementScenario scenario = sample.scenario;
    if (scenario.rule != rule) {
      rule = scenario.rule;
      text.write('  @rule-tag\n  Rule: $rule\n\n');
    }
    for (final String tag in sample.tags) {
      text.write('    $tag\n');
    }
    text.write('    ${scenario.name}\n');
    for (final String step in const LineSplitter().convert(scenario.steps)) {
      text.write('      $step\n');
    }
    text.write('\n');
  }
  return text.toString();
}

AgentFindingsByScenario indexFindings(List<RequirementSample> samples) {
  final AgentFindingsByScenario findings =
      <String, Map<String, AgentFindings>>{};
  for (final RequirementSample sample in samples) {
    final RequirementScenario scenario = sample.scenario;
    final Map<String, AgentFindings> featureFindings = findings.putIfAbsent(
      scenario.feature,
      () => <String, AgentFindings>{},
    );
    featureFindings[scenario.name] = sample.findings;
  }
  return findings;
}

String writeMetadata(List<RequirementSample> samples) {
  final Map<String, Map<String, Map<String, int>>> metadata =
      <String, Map<String, Map<String, int>>>{};
  for (final RequirementSample sample in samples) {
    final Map<String, Map<String, int>> featureFields = metadata.putIfAbsent(
      sample.scenario.feature,
      () => <String, Map<String, int>>{},
    );
    featureFields[sample.scenario.name] = <String, int>{
      'checks': sample.findings.checks,
      'tests': sample.findings.tests,
    };
  }
  return jsonEncode(metadata);
}

FakeRepositoryFile textFile({
  required String address,
  required String path,
  required String text,
}) {
  return FakeRepositoryFile(
    repositoryAddress: address,
    path: path,
    size: _fileSize,
    preview: TextFilePreview(text),
  );
}

List<FakeRepositoryFile> writeRequirementFiles({
  required String address,
  required List<RequirementSample> samples,
}) {
  return <FakeRepositoryFile>[
    for (final String path in _listPaths(samples))
      textFile(
        address: address,
        path: path,
        text: writeFeatureText(<RequirementSample>[
          for (final RequirementSample sample in samples)
            if (sample.scenario.path == path) sample,
        ]),
      ),
    textFile(
      address: address,
      path: metadataPath,
      text: writeMetadata(samples),
    ),
    textFile(
      address: address,
      path: 'requirements/notes.md',
      text: 'Scenario: only a note',
    ),
    textFile(
      address: address,
      path: 'requirements/old/past.feature',
      text: 'Scenario: from the past',
    ),
  ];
}

RequirementImportance? randomImportance(Random random) {
  return pickOne(random, <RequirementImportance?>[
    null,
    ...RequirementImportance.values,
  ]);
}

RequirementReview? randomReview(Random random, RequirementKey key) {
  if (random.nextBool()) {
    return null;
  }
  return RequirementReview(
    key: key,
    importance: randomImportance(random),
    isApproved: random.nextBool(),
  );
}
