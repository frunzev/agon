import 'package:agent_orchestration/data/models/schedule.dart';
import 'package:agent_orchestration/screens/task_form/task_form_values.dart';

RepeatChoice describeRepeat(Schedule? schedule) {
  return switch (schedule) {
    null => RepeatChoice.none,
    HourlySchedule() => RepeatChoice.hourly,
    DailySchedule() => RepeatChoice.daily,
    WeeklySchedule() => RepeatChoice.weekly,
  };
}
