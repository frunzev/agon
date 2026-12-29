import 'package:agent_orchestration/data/models/schedule.dart';

int minuteOfDay(ScheduleTime time) {
  return time.hour * Duration.minutesPerHour + time.minute;
}
