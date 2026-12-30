import 'dart:math';

import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_rules.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/local_clock_changes.dart';
import 'support/schedule_scope_run_tables.dart';

const Duration _oneHour = Duration(hours: 1);

typedef _HourlyRun = ({
  HourlySchedule schedule,
  DateTime moment,
  DateTime nextRun,
});

HourlySchedule _randomHourlySchedule(Random random) {
  return HourlySchedule(minute: random.nextInt(Duration.minutesPerHour));
}

DateTime _randomLocalMoment(Random random, List<DateTime> clockChanges) {
  if (random.nextBool()) {
    return randomLocalMoment(random);
  }
  return randomMomentNearClockChange(random, clockChanges);
}

_HourlyRun _findRandomHourlyRun(Random random, List<DateTime> clockChanges) {
  final HourlySchedule schedule = _randomHourlySchedule(random);
  final DateTime moment = _randomLocalMoment(random, clockChanges);
  return (
    schedule: schedule,
    moment: moment,
    nextRun: findNextRunAfter(schedule, moment),
  );
}

List<_HourlyRun> _findRandomHourlyRuns(int seed) {
  final Random random = seededRandom(seed);
  final List<DateTime> clockChanges = findLocalClockChanges();
  return <_HourlyRun>[
    for (int i = 0; i < propertyIterations * 2; i += 1)
      _findRandomHourlyRun(random, clockChanges),
  ];
}

void main() {
  test('test_find_next_run_after_property_matches_the_shared_next_run_'
      'table', () {
    final List<SharedNextRunCase> cases = readSharedNextRunCases();

    for (final SharedNextRunCase sharedCase in cases) {
      final DateTime nextRun = findNextRunAfter(
        sharedCase.schedule,
        sharedCase.after,
      );

      expect(nextRun, sharedCase.next, reason: '${sharedCase.after}');
      expect(nextRun.isUtc, isTrue);
    }
  });

  test('test_find_hour_start_property_hourly_runs_wait_at_most_an_hour', () {
    for (final _HourlyRun run in _findRandomHourlyRuns(88201)) {
      final Duration wait = run.nextRun.difference(run.moment);
      expect(wait > Duration.zero, isTrue, reason: '$run');
      expect(wait <= _oneHour, isTrue, reason: '$run');
    }
  });

  test('test_find_hour_start_property_hourly_runs_keep_their_local_'
      'minute', () {
    for (final _HourlyRun run in _findRandomHourlyRuns(88202)) {
      expect(run.nextRun.minute, run.schedule.minute, reason: '$run');
      expect(run.nextRun.second, 0);
    }
  });

  test('test_find_hour_start_property_hourly_runs_come_one_hour_apart', () {
    for (final _HourlyRun run in _findRandomHourlyRuns(88203)) {
      final DateTime runAfterThat = findNextRunAfter(
        run.schedule,
        run.nextRun,
      );

      expect(
        runAfterThat.difference(run.nextRun),
        _oneHour,
        reason: '${run.nextRun}',
      );
    }
  });
}
