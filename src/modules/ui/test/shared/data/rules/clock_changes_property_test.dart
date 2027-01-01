import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/rules/clock_changes.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_time_zone.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fixed_clock.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_schedules.dart';
import '../../../support/zone_clock.dart';

const int _iterations = 40;
const int _hoursAhead = 9 * 365 * Duration.hoursPerDay;

DateTime _randomLaterMoment(Random random, DateTime now) {
  return now.add(
    Duration(
      hours: random.nextInt(_hoursAhead),
      minutes: random.nextInt(Duration.minutesPerHour),
    ),
  );
}

void main() {
  test('test_find_coming_clock_changes_property_finds_every_change', () {
    final Random random = seededRandom(20270125);

    for (int i = 0; i < _iterations; i += 1) {
      final ZoneClock clock = randomZoneClock(random);

      final List<ClockChange> found = findComingClockChanges(clock);

      expect(
        <(DateTime, int)>[
          for (final ClockChange change in found)
            (change.at, change.shiftMinutes),
        ],
        <(DateTime, int)>[
          for (final OffsetChange change in clock.offsetChanges)
            (change.at, (change.offset - clock.startOffset).inMinutes),
        ],
      );
    }
  });

  test('test_find_coming_clock_changes_property_a_steady_clock_has_none', () {
    final Random random = seededRandom(20270126);

    for (int i = 0; i < _iterations; i += 1) {
      final Clock clock = FixedClock(randomUtcMoment(random));

      expect(findComingClockChanges(clock), isEmpty);
    }
  });

  test('test_find_clock_shift_at_property_follows_the_clock', () {
    final Random random = seededRandom(20270127);

    for (int i = 0; i < _iterations; i += 1) {
      final ZoneClock clock = randomZoneClock(random);
      final List<ClockChange> clockChanges = findComingClockChanges(clock);
      final DateTime later = _randomLaterMoment(random, clock.now());

      expect(
        findClockShiftAt(clockChanges, later),
        clock.utcOffsetAt(later) - clock.startOffset,
      );
    }
  });

  test('test_read_schedule_in_local_time_property_shows_the_same_time_all_'
      'year', () {
    final Random random = seededRandom(20270128);

    for (int i = 0; i < _iterations; i += 1) {
      final ZoneClock clock = randomZoneClock(random);
      final Schedule localSchedule = randomDailyOrWeeklySchedule(random);

      final Schedule saved = prepareScheduleForServer(localSchedule, clock);
      final Schedule kept = decodeSchedule(encodeSchedule(saved));
      final Schedule shown = readScheduleInLocalTime(
        kept,
        clock.movedTo(_randomLaterMoment(random, clock.now())),
      );

      expect(encodeSchedule(shown), encodeSchedule(localSchedule));
    }
  });
}
