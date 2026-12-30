import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/message_steps.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/random_moments.dart';
import '../../../support/random_inputs.dart';
import '../../../support/rules/run_changes.dart';
import '../../../support/run_copies.dart';
import 'support/random_runs_with_steps.dart';
import 'support/timed_run_steps.dart';

const Duration _oneSecond = Duration(seconds: 1);
const DeviceId _runnerId = DeviceId('timed-runner');

final DateTime _endMoment = timelineStart.add(const Duration(minutes: 1));

typedef _TimedRun = ({int count, List<StepSpan> spans, Run run});

_TimedRun _randomTimedRun(Random random) {
  final int count = 1 + random.nextInt(largestTimedStepCount);
  final List<StepSpan> spans = randomConsecutiveSpans(random, count);
  final Run run = buildTimedRun(
    steps: buildStepsOverSpans(spans),
    status: randomRunStatus(random),
  );
  return (count: count, spans: spans, run: run);
}

RunStep _buildBegunStep(
  int index, {
  required StepStatus status,
  required DateTime? finishedAt,
}) {
  final RunStep step = buildTimedStep(
    name: 'begun $index',
    status: status,
    startedAt: timelineStart.add(_oneSecond * (index + 1)),
    finishedAt: finishedAt,
    earlierRounds: const <EarlierRound>[],
  );
  return placeStepOnRunner(step, _runnerId);
}

void main() {
  test('test_find_message_step_property_answers_with_a_step_of_the_run', () {
    final Random random = seededRandom(78001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = randomRunWithSteps(random);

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
      final _TimedRun timed = _randomTimedRun(random);
      final List<StepSpan> spans = timed.spans;
      final Run run = timed.run;
      final int runningIndex = random.nextInt(timed.count);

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
        final _TimedRun timed = _randomTimedRun(random);
        final List<StepSpan> spans = timed.spans;
        final Run run = timed.run;
        final int nextIndex = random.nextInt(timed.count);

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

  test('test_find_message_step_property_after_stop_names_the_woken_step', () {
    final Random random = seededRandom(78007);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int begunCount = random.nextInt(largestTimedStepCount);
      final List<RunStep> steps = <RunStep>[
        for (int index = 0; index < begunCount; index += 1)
          _buildBegunStep(index, status: StepStatus.running, finishedAt: null),
        if (begunCount > 0)
          buildTimedStep(
            name: 'question',
            status: StepStatus.waitingForPerson,
            startedAt: _endMoment.subtract(_oneSecond),
            finishedAt: null,
            earlierRounds: const <EarlierRound>[],
          ),
        buildTimedStep(
          name: 'road not taken',
          status: StepStatus.skipped,
          startedAt: null,
          finishedAt: timelineStart,
          earlierRounds: const <EarlierRound>[],
        ),
        buildTimedStep(
          name: 'not begun',
          status: StepStatus.waiting,
          startedAt: null,
          finishedAt: null,
          earlierRounds: const <EarlierRound>[],
        ),
      ]..shuffle(random);
      final Run active = buildTimedRun(
        steps: steps,
        status: RunStatus.running,
      );

      final RunStep step = findMessageStep(
        run: buildCancelledRun(active, _endMoment),
        sentAt: _endMoment.add(_oneSecond),
      );

      final String lastBegunName = 'begun ${begunCount - 1}';
      expect(step.name, begunCount == 0 ? 'not begun' : lastBegunName);
    }
  });

  test('test_find_message_step_property_done_run_names_the_last_begun', () {
    final Random random = seededRandom(78008);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int count = 1 + random.nextInt(largestTimedStepCount);
      final List<RunStep> steps = <RunStep>[
        for (int index = 0; index < count; index += 1)
          _buildBegunStep(
            index,
            status: StepStatus.done,
            finishedAt: _endMoment,
          ),
      ]..shuffle(random);

      final RunStep step = findMessageStep(
        run: buildTimedRun(steps: steps, status: RunStatus.done),
        sentAt: _endMoment.add(_oneSecond),
      );

      expect(step.name, 'begun ${count - 1}');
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
