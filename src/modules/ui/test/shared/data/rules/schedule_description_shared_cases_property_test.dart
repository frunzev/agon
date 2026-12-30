import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_rules.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/sample_records.dart';
import 'support/schedule_scope_run_tables.dart';

const String _descriptionListName = 'schedule_descriptions';
const int _nightEndsBeforeHour = 6;
const String _nightWord = 'night';

void main() {
  test('test_describe_schedule_property_matches_the_shared_table', () {
    final List<SharedCase> cases = readSharedScheduleModelCases(
      _descriptionListName,
    );

    expect(cases, isNotEmpty);
    for (final SharedCase sharedCase in cases) {
      final Schedule schedule = node.decodeSchedule(sharedCase['schedule']);

      expect(
        describeSchedule(schedule),
        sharedCase['description'],
        reason: '${sharedCase['schedule']}',
      );
    }
  });

  test('test_describe_schedule_property_daily_before_six_reads_as_night', () {
    final Random random = seededRandom(72701);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScheduleTime at = randomScheduleTime(random);

      final String description = describeSchedule(DailySchedule(at: at));

      final String period = at.hour < _nightEndsBeforeHour
          ? _nightWord
          : 'day';
      expect(description, 'Every $period at ${formatScheduleTime(at)}');
    }
  });

  test('test_describe_schedule_property_weekly_never_reads_as_night', () {
    final Random random = seededRandom(72702);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Weekday on = pickOne(random, Weekday.values);
      final ScheduleTime at = randomScheduleTime(random);

      final String description = describeSchedule(
        WeeklySchedule(on: on, at: at),
      );

      expect(description, isNot(contains(_nightWord)));
      expect(description, 'Every ${on.label} at ${formatScheduleTime(at)}');
    }
  });
}
