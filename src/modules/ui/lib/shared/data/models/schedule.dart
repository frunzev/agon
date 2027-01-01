import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum Weekday implements WireNamed {
  monday('Mon', 'Monday'),
  tuesday('Tue', 'Tuesday'),
  wednesday('Wed', 'Wednesday'),
  thursday('Thu', 'Thursday'),
  friday('Fri', 'Friday'),
  saturday('Sat', 'Saturday'),
  sunday('Sun', 'Sunday');

  Weekday(this.wireName, this.label);

  @override
  final String wireName;
  final String label;

  static Weekday decode(Object? json) => decodeWireName(values, json);

  int get isoNumber => index + 1;

  static Weekday fromIsoNumber(int isoNumber) {
    if (isoNumber < DateTime.monday || isoNumber > DateTime.sunday) {
      throw RangeError.range(isoNumber, DateTime.monday, DateTime.sunday);
    }
    return Weekday.values[isoNumber - 1];
  }
}

final class ScheduleTime {
  ScheduleTime({required this.hour, required this.minute}) {
    if (hour < 0 || hour >= Duration.hoursPerDay) {
      throw RangeError.range(hour, 0, Duration.hoursPerDay - 1, 'hour');
    }
    if (minute < 0 || minute >= Duration.minutesPerHour) {
      throw RangeError.range(minute, 0, Duration.minutesPerHour - 1);
    }
  }

  final int hour;
  final int minute;
}

final class ClockChange {
  const ClockChange({required this.at, required this.shiftMinutes});

  final DateTime at;
  final int shiftMinutes;
}

sealed class Schedule {
  const Schedule();

  List<ClockChange> get clockChanges => const <ClockChange>[];
}

final class HourlySchedule extends Schedule {
  HourlySchedule({required this.minute}) {
    if (minute < 0 || minute >= Duration.minutesPerHour) {
      throw RangeError.range(minute, 0, Duration.minutesPerHour - 1);
    }
  }

  final int minute;
}

final class DailySchedule extends Schedule {
  const DailySchedule({
    required this.at,
    this.clockChanges = const <ClockChange>[],
  });

  final ScheduleTime at;
  @override
  final List<ClockChange> clockChanges;
}

final class WeeklySchedule extends Schedule {
  const WeeklySchedule({
    required this.on,
    required this.at,
    this.clockChanges = const <ClockChange>[],
  });

  final Weekday on;
  final ScheduleTime at;
  @override
  final List<ClockChange> clockChanges;
}
