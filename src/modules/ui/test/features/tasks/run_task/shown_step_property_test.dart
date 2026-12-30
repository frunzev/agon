import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/shown_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../shared/data/rules/support/random_progress_runs.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_copies.dart';
import '../../../support/run_step_status_change.dart';
import 'support/random_runs_with_steps.dart';
import 'support/timed_run_steps.dart';

const String _unknownStepName = '\u0000no such step';
const List<StepStatus> _statusesOfPersonSteps = <StepStatus>[
  StepStatus.waitingForPerson,
  StepStatus.done,
  StepStatus.skipped,
];

typedef _PlacedStep = ({Run run, int position});

Run _randomRunWithout(Random random, StepStatus leftOut) {
  final List<StepStatus> statuses = <StepStatus>[
    for (final StepStatus status in StepStatus.values)
      if (status != leftOut) status,
  ];
  final Run run = randomRunWithSteps(random);
  final List<RunStep> steps = <RunStep>[
    for (final RunStep step in run.steps)
      if (step.status == leftOut)
        step.withStatus(pickOne(random, statuses))
      else
        step,
  ];
  return buildTimedRun(steps: steps, status: run.status);
}

RunStep _buildShownStep(StepStatus status, {required DateTime? startedAt}) {
  return buildTimedStep(
    name: 'shown step',
    status: status,
    startedAt: startedAt,
    finishedAt: null,
    earlierRounds: const <EarlierRound>[],
  );
}

_PlacedStep _placeInRandomRun(Random random, RunStep step) {
  final Run run = randomRunWithSteps(random);
  final int position = random.nextInt(run.steps.length + 1);
  final List<RunStep> steps = List<RunStep>.of(run.steps);
  steps.insert(position, step);
  return (
    run: buildTimedRun(steps: steps, status: run.status),
    position: position,
  );
}

bool _isKnownStep(Run run, RunStep step) {
  return run.steps.any((RunStep known) => identical(known, step));
}

void main() {
  test('test_choose_default_shown_step_property_running_step_comes_first', () {
    final Random random = seededRandom(79001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = randomRunWithSteps(random);
      final List<RunStep> running = <RunStep>[
        for (final RunStep step in run.steps)
          if (step.status == StepStatus.running) step,
      ];
      if (running.isEmpty) {
        continue;
      }

      expect(identical(chooseDefaultShownStep(run), running.first), isTrue);
    }
  });

  test('test_choose_default_shown_step_property_else_the_latest_started', () {
    final Random random = seededRandom(79002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = _randomRunWithout(random, StepStatus.running);
      final List<DateTime> starts = <DateTime>[
        for (final RunStep step in run.steps) ?step.startedAt,
      ];
      if (starts.isEmpty) {
        continue;
      }

      final RunStep shown = chooseDefaultShownStep(run);

      final DateTime? shownStart = shown.startedAt;
      expect(shownStart, isNotNull);
      for (final DateTime start in starts) {
        expect(start.isAfter(shownStart!), isFalse);
      }
    }
  });

  test(
    'test_choose_default_shown_step_property_unstarted_shows_the_first',
    () {
      final Random random = seededRandom(79003);

      for (int i = 0; i < propertyIterations; i += 1) {
        final List<RunStep> steps = <RunStep>[
          for (final RunStep step in _randomRunWithout(
            random,
            StepStatus.running,
          ).steps)
            buildTimedStep(
              name: step.name,
              status: step.status,
              startedAt: null,
              finishedAt: step.finishedAt,
              earlierRounds: step.earlierRounds,
            ),
        ];
        final Run run = buildTimedRun(steps: steps, status: RunStatus.queued);

        expect(
          identical(chooseDefaultShownStep(run), run.steps.first),
          isTrue,
        );
      }
    },
  );

  test(
    'test_choose_default_shown_step_property_answers_a_step_of_the_run',
    () {
      final Random random = seededRandom(79004);

      for (int i = 0; i < propertyIterations; i += 1) {
        final Run run = randomRunWithSteps(random);

        expect(_isKnownStep(run, chooseDefaultShownStep(run)), isTrue);
      }
    },
  );

  test('test_find_step_with_work_property_person_steps_show_the_work', () {
    final Random random = seededRandom(270351);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunStep personStep = _buildShownStep(
        pickOne(random, _statusesOfPersonSteps),
        startedAt: timelineStart,
      );
      final _PlacedStep placed = _placeInRandomRun(random, personStep);

      final RunStep step = findStepWithWork(
        run: placed.run,
        shownStep: personStep,
      );

      final List<RunStep> earlierWork = <RunStep>[
        for (final RunStep earlier in placed.run.steps.take(placed.position))
          if (earlier.runner != null && earlier.startedAt != null) earlier,
      ];
      if (earlierWork.isEmpty) {
        expect(identical(step, personStep), isTrue);
        continue;
      }
      expect(earlierWork.contains(step), isTrue);
      for (final RunStep earlier in earlierWork) {
        expect(step.startedAt!.isBefore(earlier.startedAt!), isFalse);
      }
    }
  });

  test('test_find_step_with_work_property_an_agent_shows_its_own_work', () {
    final Random random = seededRandom(270352);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunStep startedStep = _buildShownStep(
        pickOne(random, StepStatus.values),
        startedAt: timelineStart,
      );
      final RunStep agentStep = placeStepOnRunner(startedStep, holdingRunner);
      final _PlacedStep placed = _placeInRandomRun(random, agentStep);

      final RunStep step = findStepWithWork(
        run: placed.run,
        shownStep: agentStep,
      );

      expect(identical(step, agentStep), isTrue);
    }
  });

  test('test_find_step_with_work_property_running_or_unstarted_stay', () {
    final Random random = seededRandom(270353);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunStep shownStep = pickOne(random, <RunStep>[
        _buildShownStep(StepStatus.running, startedAt: timelineStart),
        _buildShownStep(pickOne(random, StepStatus.values), startedAt: null),
      ]);
      final _PlacedStep placed = _placeInRandomRun(random, shownStep);

      final RunStep step = findStepWithWork(
        run: placed.run,
        shownStep: shownStep,
      );

      expect(identical(step, shownStep), isTrue);
    }
  });

  test('test_find_shown_step_property_a_chosen_step_wins', () {
    final Random random = seededRandom(79005);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = randomRunWithSteps(random);
      final RunStep chosen = pickOne(random, run.steps);

      final RunStep shown = findShownStep(
        run: run,
        chosenStepName: chosen.name,
      );

      expect(identical(shown, chosen), isTrue);
    }
  });

  test('test_find_shown_step_property_no_or_unknown_choice_shows_default', () {
    final Random random = seededRandom(79006);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = randomRunWithSteps(random);
      final String? choice = pickOne(random, <String?>[
        null,
        _unknownStepName,
        '$_unknownStepName${randomHostileText(random)}',
      ]);

      final RunStep shown = findShownStep(run: run, chosenStepName: choice);

      expect(identical(shown, chooseDefaultShownStep(run)), isTrue);
    }
  });

  test('test_find_shown_step_property_answers_a_step_of_the_run', () {
    final Random random = seededRandom(79007);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = randomRunWithSteps(random);
      final String? choice = random.nextBool()
          ? null
          : randomHostileText(random);

      final RunStep shown = findShownStep(run: run, chosenStepName: choice);

      expect(_isKnownStep(run, shown), isTrue);
    }
  });

  test('test_find_shown_step_property_refuses_a_run_without_steps', () {
    final Random random = seededRandom(79008);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = buildTimedRun(
        steps: const <RunStep>[],
        status: randomRunStatus(random),
      );

      expect(
        () =>
            findShownStep(run: run, chosenStepName: randomHostileText(random)),
        throwsStateError,
      );
    }
  });
}
