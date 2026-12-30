import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter_test/flutter_test.dart';

import '../rules/support/schedule_scope_run_tables.dart';

const String _everyWeekWireName = 'week';

int _readNumber(SharedCase sharedCase, String field) {
  return sharedCase[field]! as int;
}

String _readText(SharedCase sharedCase, String field) {
  return sharedCase[field]! as String;
}

bool _readIsValid(SharedCase sharedCase) {
  return sharedCase['is_valid']! as bool;
}

void main() {
  test('test_weekday_label_property_matches_the_shared_table', () {
    for (final SharedCase weekdayCase in readSharedScheduleModelCases(
      'weekdays',
    )) {
      final Weekday weekday = Weekday.decode(
        _readText(weekdayCase, 'wire_name'),
      );

      expect(weekday.label, _readText(weekdayCase, 'label'));
    }
  });

  test('test_weekday_iso_number_property_matches_the_shared_table', () {
    final List<SharedCase> weekdayCases = readSharedScheduleModelCases(
      'weekdays',
    );
    final List<int> isoNumbers = <int>[];

    for (final SharedCase weekdayCase in weekdayCases) {
      final Weekday weekday = Weekday.decode(
        _readText(weekdayCase, 'wire_name'),
      );
      isoNumbers.add(weekday.isoNumber);

      expect(weekday.isoNumber, _readNumber(weekdayCase, 'iso_number'));
    }
    expect(isoNumbers, <int>[
      for (final Weekday day in Weekday.values) day.isoNumber,
    ]);
  });

  test('test_from_iso_number_property_matches_the_shared_table', () {
    for (final SharedCase weekdayCase in readSharedScheduleModelCases(
      'weekdays',
    )) {
      final int isoNumber = _readNumber(weekdayCase, 'iso_number');

      final Weekday weekday = Weekday.fromIsoNumber(isoNumber);

      expect(weekday.label, _readText(weekdayCase, 'label'));
      expect(weekday.wireName, _readText(weekdayCase, 'wire_name'));
    }
  });

  test('test_schedule_time_constructor_property_agrees_with_shared_table', () {
    for (final SharedCase timeCase in readSharedScheduleModelCases(
      'times_of_day',
    )) {
      final int hour = _readNumber(timeCase, 'hour');
      final int minute = _readNumber(timeCase, 'minute');

      if (_readIsValid(timeCase)) {
        final ScheduleTime time = ScheduleTime(hour: hour, minute: minute);
        expect(<int>[time.hour, time.minute], <int>[hour, minute]);
      } else {
        expect(
          () => ScheduleTime(hour: hour, minute: minute),
          throwsRangeError,
          reason: '$hour:$minute',
        );
      }
    }
  });

  test(
    'test_weekly_schedule_constructor_property_agrees_with_shared_table',
    () {
      for (final SharedCase timeCase in readSharedScheduleModelCases(
        'times_of_day',
      )) {
        final Map<String, Object?> wireSchedule = <String, Object?>{
          'every': _everyWeekWireName,
          'on': Weekday.sunday.wireName,
          'at': <String, Object?>{
            'hour': _readNumber(timeCase, 'hour'),
            'minute': _readNumber(timeCase, 'minute'),
          },
        };

        if (_readIsValid(timeCase)) {
          final Schedule schedule = node.decodeSchedule(wireSchedule);
          expect(schedule, isA<WeeklySchedule>());
        } else {
          expect(
            () => node.decodeSchedule(wireSchedule),
            throwsFormatException,
          );
        }
      }
    },
  );

  test(
    'test_hourly_schedule_constructor_property_agrees_with_shared_table',
    () {
      for (final SharedCase minuteCase in readSharedScheduleModelCases(
        'hourly_minutes',
      )) {
        final int minute = _readNumber(minuteCase, 'minute');

        if (_readIsValid(minuteCase)) {
          expect(HourlySchedule(minute: minute).minute, minute);
        } else {
          expect(
            () => HourlySchedule(minute: minute),
            throwsRangeError,
            reason: '$minute',
          );
        }
      }
    },
  );

  test('test_agent_kind_label_property_matches_the_shared_table', () {
    for (final SharedCase kindCase in readSharedScheduleModelCases(
      'agent_kinds',
    )) {
      final String wireName = _readText(kindCase, 'wire_name');

      final AgentKind kind = AgentKind.decode(wireName);

      expect(kind.label, _readText(kindCase, 'label'));
      expect(kind.wireName, wireName);
    }
  });
}
