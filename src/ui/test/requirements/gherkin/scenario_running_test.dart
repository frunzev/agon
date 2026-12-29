import 'package:flutter_test/flutter_test.dart';

import 'feature_model.dart';
import 'recording_steps.dart';
import 'scenario_running.dart';

void main() {
  test('a feature without a tagged scenario is refused', () async {
    final List<String> texts = recordingTexts(<int>[1]);

    await expectLater(
      runTaggedScenarios<RecordingWorld>(
        feature: featureOf(<Scenario>[
          scenarioOf('S', <String>['@other'], texts),
        ]),
        tag: '@run',
        steps: recordingSteps,
        createWorld: RecordingWorld.new,
      ),
      throwsA(
        isA<NoTaggedScenario>().having(
          (NoTaggedScenario failure) => '$failure',
          'message',
          'no scenario of F carries the tag @run',
        ),
      ),
    );
  });

  test('a text capture reaches the handler', () async {
    final RecordingWorld world = RecordingWorld();

    await runScenario<RecordingWorld>(
      scenario: scenarioOf('S', <String>[], <String>[
        'the text "office-pc" is recorded',
      ]),
      steps: recordingSteps,
      world: world,
    );

    expect(world.records, <String>['office-pc']);
  });

  test('an expect failure in a handler becomes a failed step', () async {
    final RecordingWorld world = RecordingWorld()..records.add('earlier');

    await expectLater(
      runScenario<RecordingWorld>(
        scenario: scenarioOf('S', <String>[], <String>['the world is fresh']),
        steps: recordingSteps,
        world: world,
      ),
      throwsA(
        isA<FailedStep>()
            .having(
              (FailedStep failure) => failure.text,
              'text',
              'the world '
                  'is fresh',
            )
            .having(
              (FailedStep failure) => failure.message,
              'message',
              contains('the world was used before'),
            ),
      ),
    );
  });
}
