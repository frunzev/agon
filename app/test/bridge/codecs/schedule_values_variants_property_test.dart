import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/schedule_values.dart';

import '../../support/random_inputs.dart';
import '../support/random_work_json.dart';
import '../support/wire_contract_checks.dart';
import '../support/wire_encoded_model.dart';
import '../support/wire_encoded_schedules.dart';
import '../support/wire_json_edits.dart';

const String _everyField = 'every';

HourlySchedule _randomEveryHour(Random random) {
  return HourlySchedule(minute: random.nextInt(Duration.minutesPerHour));
}

DailySchedule _randomEveryDay(Random random) {
  return DailySchedule(at: decodeScheduleTime(randomScheduleTimeJson(random)));
}

WeeklySchedule _randomEveryWeek(Random random) {
  return WeeklySchedule(
    on: pickOne(random, Weekday.values),
    at: decodeScheduleTime(randomScheduleTimeJson(random)),
  );
}

void _expectDecodesToSameSchedule(Schedule schedule) {
  final Schedule reread = decodeSchedule(
    rereadThroughWire(encodeSchedule(schedule)),
  );

  expect(reread.runtimeType, schedule.runtimeType);
  expectPlainJsonThatDecodesBack(
    WireEncodedModel<Schedule>(model: schedule, encodeModel: encodeSchedule),
    decodeWireEncodedSchedule,
  );
}

void main() {
  test('test_every_hour_to_json_property_writes_exactly_node_fields', () {
    final Random random = seededRandom(53401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject encoded = encodeSchedule(_randomEveryHour(random));

      expect(encoded.keys.toSet(), equals(<String>{_everyField, 'minute'}));
      expect(encoded[_everyField], 'hour');
    }
  });

  test('test_every_hour_to_json_property_keeps_the_minute', () {
    final Random random = seededRandom(53402);

    for (int i = 0; i < propertyIterations; i += 1) {
      final HourlySchedule schedule = _randomEveryHour(random);

      expect(encodeSchedule(schedule)['minute'], schedule.minute);
    }
  });

  test('test_every_hour_to_json_property_decodes_back_to_every_hour', () {
    final Random random = seededRandom(53403);

    for (int i = 0; i < propertyIterations; i += 1) {
      _expectDecodesToSameSchedule(_randomEveryHour(random));
    }
  });

  test('test_every_day_to_json_property_writes_exactly_node_fields', () {
    final Random random = seededRandom(53404);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject encoded = encodeSchedule(_randomEveryDay(random));

      expect(encoded.keys.toSet(), equals(<String>{_everyField, 'at'}));
      expect(encoded[_everyField], 'day');
    }
  });

  test('test_every_day_to_json_property_keeps_the_time_of_day', () {
    final Random random = seededRandom(53405);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DailySchedule schedule = _randomEveryDay(random);

      expect(
        encodeSchedule(schedule)['at'],
        equals(encodeScheduleTime(schedule.at)),
      );
    }
  });

  test('test_every_day_to_json_property_decodes_back_to_every_day', () {
    final Random random = seededRandom(53406);

    for (int i = 0; i < propertyIterations; i += 1) {
      _expectDecodesToSameSchedule(_randomEveryDay(random));
    }
  });

  test('test_every_week_to_json_property_writes_exactly_node_fields', () {
    final Random random = seededRandom(53407);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject encoded = encodeSchedule(_randomEveryWeek(random));

      expect(encoded.keys.toSet(), equals(<String>{_everyField, 'on', 'at'}));
      expect(encoded[_everyField], 'week');
    }
  });

  test('test_every_week_to_json_property_keeps_the_day_and_time', () {
    final Random random = seededRandom(53408);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WeeklySchedule schedule = _randomEveryWeek(random);

      final JsonObject encoded = encodeSchedule(schedule);

      expect(encoded['on'], schedule.on.wireName);
      expect(encoded['at'], equals(encodeScheduleTime(schedule.at)));
    }
  });

  test('test_every_week_to_json_property_decodes_back_to_every_week', () {
    final Random random = seededRandom(53409);

    for (int i = 0; i < propertyIterations; i += 1) {
      _expectDecodesToSameSchedule(_randomEveryWeek(random));
    }
  });
}
