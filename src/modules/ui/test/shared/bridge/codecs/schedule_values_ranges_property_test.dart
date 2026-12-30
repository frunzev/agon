import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _widestOutOfRangeOffset = 1 << 30;
const int _hugePositiveNumber = 1 << 62;
const int _hugeNegativeNumber = -(1 << 62);
const List<int> _hoursAroundTheDay = <int>[
  _hugeNegativeNumber,
  -1,
  0,
  Duration.hoursPerDay - 1,
  Duration.hoursPerDay,
  _hugePositiveNumber,
];
const List<int> _minutesAroundTheHour = <int>[
  _hugeNegativeNumber,
  -1,
  0,
  Duration.minutesPerHour - 1,
  Duration.minutesPerHour,
  _hugePositiveNumber,
];

int _randomOutsideRange(Random random, int rangeEnd) {
  final int offset = 1 + random.nextInt(_widestOutOfRangeOffset);
  if (random.nextBool()) {
    return -offset;
  }
  return rangeEnd - 1 + offset;
}

bool _isHour(int hour) => hour >= 0 && hour < Duration.hoursPerDay;

bool _isMinute(int minute) => minute >= 0 && minute < Duration.minutesPerHour;

JsonObject _clockTimeJson({required int hour, required int minute}) {
  return <String, Object?>{'hour': hour, 'minute': minute};
}

JsonObject _hourlyScheduleJson(int minute) {
  return <String, Object?>{'every': 'hour', 'minute': minute};
}

List<JsonObject> _schedulesAt(Random random, JsonObject at) {
  final Weekday weekday = pickOne(random, Weekday.values);
  return <JsonObject>[
    <String, Object?>{'every': 'day', 'at': at},
    <String, Object?>{'every': 'week', 'on': weekday.wireName, 'at': at},
  ];
}

void main() {
  test(
    'test_decode_schedule_time_property_hour_every_hour_of_a_day_is_kept',
    () {
      final Random random = seededRandom(73501);

      for (int hour = 0; hour < Duration.hoursPerDay; hour += 1) {
        final int minute = random.nextInt(Duration.minutesPerHour);
        final JsonObject wire = _clockTimeJson(hour: hour, minute: minute);

        final ScheduleTime time = decodeScheduleTime(wire);

        expect(time.hour, hour);
        expect(time.minute, minute);
      }
    },
  );

  test(
    'test_decode_schedule_time_property_hour_outside_a_day_raises_format',
    () {
      final Random random = seededRandom(73502);

      for (int i = 0; i < propertyIterations; i += 1) {
        final JsonObject wire = _clockTimeJson(
          hour: _randomOutsideRange(random, Duration.hoursPerDay),
          minute: random.nextInt(Duration.minutesPerHour),
        );

        expect(() => decodeScheduleTime(wire), throwsFormatException);
        for (final JsonObject schedule in _schedulesAt(random, wire)) {
          expect(() => decodeSchedule(schedule), throwsFormatException);
        }
      }
    },
  );

  test('test_decode_schedule_time_property_hour_boundaries_split_exactly', () {
    final Random random = seededRandom(73503);

    for (final int hour in _hoursAroundTheDay) {
      final JsonObject wire = _clockTimeJson(
        hour: hour,
        minute: random.nextInt(Duration.minutesPerHour),
      );

      if (_isHour(hour)) {
        expect(decodeScheduleTime(wire).hour, hour);
      } else {
        expect(() => decodeScheduleTime(wire), throwsFormatException);
      }
    }
  });

  test('test_decode_schedule_property_minute_every_minute_is_kept', () {
    final Random random = seededRandom(73504);

    for (int minute = 0; minute < Duration.minutesPerHour; minute += 1) {
      final int hour = random.nextInt(Duration.hoursPerDay);

      final ScheduleTime time = decodeScheduleTime(
        _clockTimeJson(hour: hour, minute: minute),
      );
      final Schedule hourly = decodeSchedule(_hourlyScheduleJson(minute));

      expect(time.minute, minute);
      expect(time.hour, hour);
      expect(hourly, isA<HourlySchedule>());
      expect((hourly as HourlySchedule).minute, minute);
    }
  });

  test('test_decode_schedule_property_minute_outside_hour_raises_format', () {
    final Random random = seededRandom(73505);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int minute = _randomOutsideRange(random, Duration.minutesPerHour);
      final JsonObject wire = _clockTimeJson(
        hour: random.nextInt(Duration.hoursPerDay),
        minute: minute,
      );

      expect(() => decodeScheduleTime(wire), throwsFormatException);
      expect(
        () => decodeSchedule(_hourlyScheduleJson(minute)),
        throwsFormatException,
      );
      for (final JsonObject schedule in _schedulesAt(random, wire)) {
        expect(() => decodeSchedule(schedule), throwsFormatException);
      }
    }
  });

  test('test_decode_schedule_property_minute_boundaries_split_exactly', () {
    final Random random = seededRandom(73506);

    for (final int minute in _minutesAroundTheHour) {
      final JsonObject wire = _clockTimeJson(
        hour: random.nextInt(Duration.hoursPerDay),
        minute: minute,
      );
      final JsonObject hourly = _hourlyScheduleJson(minute);

      if (_isMinute(minute)) {
        expect(decodeScheduleTime(wire).minute, minute);
        expect(decodeSchedule(hourly), isA<HourlySchedule>());
      } else {
        expect(() => decodeScheduleTime(wire), throwsFormatException);
        expect(() => decodeSchedule(hourly), throwsFormatException);
      }
    }
  });

  test('test_decode_schedule_time_property_accepts_only_clock_times', () {
    final Random random = seededRandom(73507);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int hour = random.nextBool()
          ? random.nextInt(Duration.hoursPerDay)
          : _randomOutsideRange(random, Duration.hoursPerDay);
      final int minute = random.nextBool()
          ? random.nextInt(Duration.minutesPerHour)
          : _randomOutsideRange(random, Duration.minutesPerHour);
      final JsonObject wire = _clockTimeJson(hour: hour, minute: minute);

      if (_isHour(hour) && _isMinute(minute)) {
        final ScheduleTime time = decodeScheduleTime(wire);
        expect(<int>[time.hour, time.minute], <int>[hour, minute]);
      } else {
        expect(() => decodeScheduleTime(wire), throwsFormatException);
      }
    }
  });
}
