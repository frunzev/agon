import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/screens/task_run/message_steps.dart';

import '../../bridge/support/random_moments.dart';
import '../../data/rules/support/random_progress_runs.dart';
import '../../support/random_inputs.dart';
import 'support/timed_run_steps.dart';

const Duration _oneSecond = Duration(seconds: 1);

Run _randomRunWithSteps(Random random) {
  final List<RunStep> steps = randomProgressSteps(random);
  if (steps.isEmpty) {
    return _randomRunWithSteps(random);
  }
  return buildProgressRun(
    random,
    status: pickOne(random, RunStatus.values),
    steps: steps,
  );
}

void main() {
  test('test_find_message_step_property_answers_with_a_step_of_the_run', () {
    final Random random = seededRandom(78001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = _randomRunWithSteps(random);

      final RunStep step = findMessageStep(
        run: run,
        sentAt: randomPreciseMoment(random),
      );

      expect(run.steps.any((RunStep known) => identical(known, step)), isTrue);
    }
  });

  test('test_find_message_step_property_goes_to_the_step_running_then', () {
    final Random random = seededRandom(78002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int count = 1 + random.nextInt(largestTimedStepCount);
      final List<StepSpan> spans = randomConsecutiveSpans(random, count);
      final Run run = buildTimedRun(
        steps: buildStepsOverSpans(spans),
        status: randomRunStatus(random),
      );
      final int runningIndex = random.nextInt(count);

      final RunStep step = findMessageStep(
        run: run,
        sentAt: randomMomentWithin(random, spans[runningIndex]),
      );

      expect(step.name, run.steps[runningIndex].name);
    }
  });

  test(
    'test_find_message_step_property_waiting_message_goes_to_next_step',
    () {
      final Random random = seededRandom(78003);

      for (int i = 0; i < propertyIterations; i += 1) {
        final int count = 1 + random.nextInt(largestTimedStepCount);
        final List<StepSpan> spans = randomConsecutiveSpans(random, count);
        final Run run = buildTimedRun(
          steps: buildStepsOverSpans(spans),
          status: randomRunStatus(random),
        );
        final int nextIndex = random.nextInt(count);

        final RunStep step = findMessageStep(
          run: run,
          sentAt: spans[nextIndex].startedAt.subtract(_oneSecond ~/ 2),
        );

        expect(step.name, run.steps[nextIndex].name);
      }
    },
  );

  test('test_find_message_step_property_unstarted_run_uses_current_step', () {
    final Random random = seededRandom(78004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<RunStep> steps = <RunStep>[
        for (
          int index = 0;
          index <= random.nextInt(largestTimedStepCount);
          index += 1
        )
          buildTimedStep(
            name: 'step $index',
            status: pickOne(random, StepStatus.values),
            startedAt: null,
            finishedAt: null,
            earlierRounds: const <EarlierRound>[],
          ),
      ];
      final Run run = buildTimedRun(
        steps: steps,
        status: randomRunStatus(random),
      );

      final RunStep step = findMessageStep(
        run: run,
        sentAt: randomPreciseMoment(random),
      );

      expect(identical(step, findCurrentStep(run)), isTrue);
    }
  });

  test(
    'test_find_message_step_property_earlier_rounds_keep_their_messages',
    () {
      final Random random = seededRandom(78005);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<StepSpan> spans = randomConsecutiveSpans(random, 3);
        final RunStep loopedStep = buildTimedStep(
          name: 'looped',
          status: StepStatus.running,
          startedAt: spans[2].startedAt,
          finishedAt: null,
          earlierRounds: <EarlierRound>[
            buildEarlierRound(spans[0].startedAt, spans[0].finishedAt!),
          ],
        );
        final RunStep middleStep = buildTimedStep(
          name: 'middle',
          status: StepStatus.done,
          startedAt: spans[1].startedAt,
          finishedAt: spans[1].finishedAt,
          earlierRounds: const <EarlierRound>[],
        );
        final List<RunStep> steps = random.nextBool()
            ? <RunStep>[loopedStep, middleStep]
            : <RunStep>[middleStep, loopedStep];
        final Run run = buildTimedRun(steps: steps, status: RunStatus.running);

        final RunStep earlyStep = findMessageStep(
          run: run,
          sentAt: randomMomentWithin(random, spans[0]),
        );
        final RunStep middle = findMessageStep(
          run: run,
          sentAt: randomMomentWithin(random, spans[1]),
        );

        expect(earlyStep.name, 'looped');
        expect(middle.name, 'middle');
      }
    },
  );

  test('test_find_message_step_property_message_after_all_uses_current', () {
    final Random random = seededRandom(78006);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int count = 1 + random.nextInt(largestTimedStepCount);
      final List<StepSpan> spans = <StepSpan>[
        for (final StepSpan span in randomConsecutiveSpans(random, count))
          (
            startedAt: span.startedAt,
            finishedAt: span.finishedAt ?? span.startedAt,
          ),
      ];
      final Run run = buildTimedRun(
        steps: buildStepsOverSpans(spans),
        status: RunStatus.done,
      );

      final RunStep step = findMessageStep(
        run: run,
        sentAt: spans.last.finishedAt!.add(_oneSecond),
      );

      expect(identical(step, findCurrentStep(run)), isTrue);
    }
  });

  test('test_find_message_step_property_run_without_steps_fails_fast', () {
    final Run run = buildTimedRun(
      steps: const <RunStep>[],
      status: RunStatus.queued,
    );

    expect(
      () => findMessageStep(run: run, sentAt: timelineStart),
      throwsStateError,
    );
  });
}
