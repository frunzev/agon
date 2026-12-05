import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_model.dart';
import 'random_features.dart';
import 'recording_steps.dart';
import 'scenario_running.dart';

const String _runTag = '@run';
const String _otherTag = '@other';
const int _largestStepCount = 6;
const int _largestScenarioCount = 5;
const int _largestGeneratedNumber = 1 << 32;

List<int> _randomNumbers(Random random, {required int least}) {
  final int count = randomCount(random, least: least, most: _largestStepCount);
  return <int>[
    for (int i = 0; i < count; i += 1) random.nextInt(_largestGeneratedNumber),
  ];
}

Future<void> _runRecording(Scenario scenario, RecordingWorld world) {
  return runScenario<RecordingWorld>(
    scenario: scenario,
    steps: recordingSteps,
    world: world,
  );
}

void main() {
  test('test_run_scenario_property_runs_every_step_in_order', () async {
    final Random random = seededRandom(601);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<int> numbers = _randomNumbers(random, least: 1);
      final RecordingWorld world = RecordingWorld();

      await _runRecording(
        scenarioOf('S', <String>[], recordingTexts(numbers)),
        world,
      );

      expect(world.records, <String>[
        for (final int number in numbers) '$number',
      ]);
    }
  });

  test(
    'test_run_scenario_property_a_failing_step_stops_the_scenario',
    () async {
      final Random random = seededRandom(602);
      for (int i = 0; i < propertyIterations; i += 1) {
        final List<int> before = _randomNumbers(random, least: 0);
        final int refused = random.nextInt(_largestGeneratedNumber);
        final String failingText = 'step $refused fails';
        final List<String> texts = <String>[
          ...recordingTexts(before),
          failingText,
          ...recordingTexts(_randomNumbers(random, least: 0)),
        ];
        final RecordingWorld world = RecordingWorld();

        await expectLater(
          _runRecording(scenarioOf('S', <String>[], texts), world),
          throwsA(
            isA<FailedStep>().having(
              (FailedStep failure) => '$failure',
              'message',
              'failed step: $failingText: refused $refused',
            ),
          ),
        );
        expect(world.records, hasLength(before.length));
      }
    },
  );

  test('test_find_step_definition_property_an_unmatched_step_is_'
      'unbound', () async {
    final Random random = seededRandom(603);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<int> before = _randomNumbers(random, least: 0);
      final String words = 'zz${randomName(random)}';
      final List<String> texts = <String>[...recordingTexts(before), words];
      final RecordingWorld world = RecordingWorld();

      await expectLater(
        _runRecording(scenarioOf('S', <String>[], texts), world),
        throwsA(
          isA<UnboundStep>().having(
            (UnboundStep failure) => '$failure',
            'message',
            'unbound step: $words',
          ),
        ),
      );
      expect(world.records, hasLength(before.length));
    }
  });

  test('test_find_step_definition_property_two_matches_are_'
      'ambiguous', () async {
    final Random random = seededRandom(604);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String text =
          'value ${random.nextInt(_largestGeneratedNumber)} is ambiguous';
      final RecordingWorld world = RecordingWorld();

      await expectLater(
        _runRecording(scenarioOf('S', <String>[], <String>[text]), world),
        throwsA(
          isA<AmbiguousStep>().having(
            (AmbiguousStep failure) => '$failure',
            'message',
            'ambiguous step: $text',
          ),
        ),
      );
      expect(world.records, isEmpty);
    }
  });

  test('test_find_step_definition_property_the_table_reaches_the_'
      'handler', () async {
    final Random random = seededRandom(605);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DataTable table = randomTable(random);
      if (table.isEmpty) {
        continue;
      }
      final Scenario scenario = Scenario(
        name: 'S',
        tags: const <String>[],
        steps: <Step>[
          Step(
            kind: StepKind.given,
            text: 'the table is recorded',
            table: table,
          ),
        ],
        line: 1,
      );
      final RecordingWorld world = RecordingWorld();

      await _runRecording(scenario, world);

      expect(world.tables, <DataTable>[table]);
    }
  });

  test('test_run_tagged_scenarios_property_reports_every_failing_tagged_'
      'one', () async {
    final Random random = seededRandom(606);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int scenarioCount = randomCount(
        random,
        least: 1,
        most: _largestScenarioCount,
      );
      final List<Scenario> scenarios = <Scenario>[];
      final List<String> expectedFailures = <String>[];
      for (int index = 0; index < scenarioCount; index += 1) {
        final bool isTagged = random.nextBool();
        final bool isFailing = random.nextBool();
        final String name = 'scenario $index';
        final String lastText = isFailing
            ? 'step $index fails'
            : 'step $index records';
        final List<String> texts = <String>['the world is fresh', lastText];
        final String tag = isTagged ? _runTag : _otherTag;
        scenarios.add(scenarioOf(name, <String>[tag], texts));
        if (isTagged && isFailing) {
          expectedFailures.add(
            '$name: failed step: step $index fails: refused $index',
          );
        }
      }
      final bool hasTagged = scenarios.any(
        (Scenario scenario) => scenario.tags.contains(_runTag),
      );
      if (!hasTagged) {
        continue;
      }
      final Future<void> run = runTaggedScenarios<RecordingWorld>(
        feature: featureOf(scenarios),
        tag: _runTag,
        steps: recordingSteps,
        createWorld: RecordingWorld.new,
      );

      if (expectedFailures.isEmpty) {
        await expectLater(run, completes);
        continue;
      }
      await expectLater(
        run,
        throwsA(
          isA<FailingScenarios>().having(
            (FailingScenarios failure) => <String>[
              for (final FailedScenario failed in failure.failedScenarios)
                '$failed',
            ],
            'failed scenarios',
            expectedFailures,
          ),
        ),
      );
    }
  });
}
