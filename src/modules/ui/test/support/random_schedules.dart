import 'dart:math';

import 'package:agent_orchestration/shared/data/models/schedule.dart';

import 'random_inputs.dart';

Schedule randomSchedule(Random random) {
  return pickOne<Schedule>(random, <Schedule>[
    HourlySchedule(minute: random.nextInt(Duration.minutesPerHour)),
    randomDailyOrWeeklySchedule(random),
    randomDailyOrWeeklySchedule(random),
  ]);
}

Schedule randomDailyOrWeeklySchedule(Random random) {
  final ScheduleTime at = ScheduleTime(
    hour: random.nextInt(Duration.hoursPerDay),
    minute: random.nextInt(Duration.minutesPerHour),
  );
  if (random.nextBool()) {
    return DailySchedule(at: at);
  }
  return WeeklySchedule(on: pickOne(random, Weekday.values), at: at);
}
