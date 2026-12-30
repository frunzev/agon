import 'dart:math';

import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_rules.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/sample_records.dart';
import 'support/schedule_clock_times.dart';

final RegExp _clockTextShape = RegExp(r'^\d\d:\d\d$');

void main() {
  test('test_format_schedule_time_property_always_two_digit_fields', () {
    final Random random = seededRandom(88301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScheduleTime time = randomScheduleTime(random);

      final String text = formatScheduleTime(time);

      expect(text, matches(_clockTextShape));
      expect(int.parse(text.substring(0, 2)), time.hour);
      expect(int.parse(text.substring(3)), time.minute);
    }
  });

  test('test_format_schedule_time_property_text_order_is_clock_order', () {
    final Random random = seededRandom(88302);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ScheduleTime first = randomScheduleTime(random);
      final ScheduleTime second = randomScheduleTime(random);

      final int textOrder = formatScheduleTime(first)
          .compareTo(formatScheduleTime(second));

      final int clockOrder = minuteOfDay(first).compareTo(minuteOfDay(second));
      expect(textOrder.sign, clockOrder.sign);
    }
  });
}
