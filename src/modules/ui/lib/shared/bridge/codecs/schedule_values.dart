import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';

export 'package:agent_orchestration/shared/data/models/schedule.dart';

const String _everyHour = 'hour';
const String _everyDay = 'day';
const String _everyWeek = 'week';
const String _clockChangesField = 'clock_changes';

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

ClockChange _decodeClockChange(Object? json) {
  final JsonObject fields = decodeObject(json);
  return ClockChange(
    at: readField(fields, 'at', decodeMoment),
    shiftMinutes: readField(fields, 'shift_minutes', decodeInteger),
  );
}

List<ClockChange> _readClockChanges(JsonObject fields) {
  return <ClockChange>[
    ...?readOptionalField(
      fields,
      _clockChangesField,
      (Object? json) => decodeList(json, _decodeClockChange),
    ),
  ];
}

JsonObject _encodeClockChanges(List<ClockChange> clockChanges) {
  return <String, Object?>{
    if (clockChanges.isNotEmpty)
      _clockChangesField: <Object?>[
        for (final ClockChange change in clockChanges)
          <String, Object?>{
            'at': encodeMoment(change.at),
            'shift_minutes': change.shiftMinutes,
          },
      ],
  };
}

Schedule decodeSchedule(Object? json) {
  final JsonObject fields = decodeObject(json);
  final String every = readField(fields, 'every', decodeText);

  return switch (every) {
    _everyHour => HourlySchedule(minute: _readMinuteOfHour(fields)),
    _everyDay => DailySchedule(
      at: readField(fields, 'at', decodeScheduleTime),
      clockChanges: _readClockChanges(fields),
    ),
    _everyWeek => WeeklySchedule(
      on: readField(fields, 'on', Weekday.decode),
      at: readField(fields, 'at', decodeScheduleTime),
      clockChanges: _readClockChanges(fields),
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
    DailySchedule(
      :final ScheduleTime at,
      :final List<ClockChange> clockChanges,
    ) =>
      <String, Object?>{
        'every': _everyDay,
        'at': encodeScheduleTime(at),
        ..._encodeClockChanges(clockChanges),
      },
    WeeklySchedule(
      :final Weekday on,
      :final ScheduleTime at,
      :final List<ClockChange> clockChanges,
    ) =>
      <String, Object?>{
        'every': _everyWeek,
        'on': on.wireName,
        'at': encodeScheduleTime(at),
        ..._encodeClockChanges(clockChanges),
      },
  };
}
