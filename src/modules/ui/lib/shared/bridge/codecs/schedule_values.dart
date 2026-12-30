import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';

export 'package:agent_orchestration/shared/data/models/schedule.dart';

const String _everyHour = 'hour';
const String _everyDay = 'day';
const String _everyWeek = 'week';

int _readHourOfDay(JsonObject fields) {
  final int hour = readField(fields, 'hour', decodeInteger);
  if (hour < 0 || hour >= Duration.hoursPerDay) {
    throw FormatException('the node sent an hour outside a day: $hour');
  }
  return hour;
}

int _readMinuteOfHour(JsonObject fields) {
  final int minute = readField(fields, 'minute', decodeInteger);
  if (minute < 0 || minute >= Duration.minutesPerHour) {
    throw FormatException('the node sent a minute outside an hour: $minute');
  }
  return minute;
}

ScheduleTime decodeScheduleTime(Object? json) {
  final JsonObject fields = decodeObject(json);
  return ScheduleTime(
    hour: _readHourOfDay(fields),
    minute: _readMinuteOfHour(fields),
  );
}

JsonObject encodeScheduleTime(ScheduleTime time) {
  return <String, Object?>{'hour': time.hour, 'minute': time.minute};
}

Schedule decodeSchedule(Object? json) {
  final JsonObject fields = decodeObject(json);
  final String every = readField(fields, 'every', decodeText);

  return switch (every) {
    _everyHour => HourlySchedule(minute: _readMinuteOfHour(fields)),
    _everyDay => DailySchedule(
      at: readField(fields, 'at', decodeScheduleTime),
    ),
    _everyWeek => WeeklySchedule(
      on: readField(fields, 'on', Weekday.decode),
      at: readField(fields, 'at', decodeScheduleTime),
    ),
    _ => throw FormatException('unknown schedule $every'),
  };
}

JsonObject encodeSchedule(Schedule schedule) {
  return switch (schedule) {
    HourlySchedule(:final int minute) => <String, Object?>{
      'every': _everyHour,
      'minute': minute,
    },
    DailySchedule(:final ScheduleTime at) => <String, Object?>{
      'every': _everyDay,
      'at': encodeScheduleTime(at),
    },
    WeeklySchedule(:final Weekday on, :final ScheduleTime at) =>
      <String, Object?>{
        'every': _everyWeek,
        'on': on.wireName,
        'at': encodeScheduleTime(at),
      },
  };
}
