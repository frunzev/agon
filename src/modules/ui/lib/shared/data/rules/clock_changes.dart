import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';

const int _daysLookedAhead = 3653;
const Duration _oneDay = Duration(days: 1);
const Duration _oneMinute = Duration(minutes: 1);

List<ClockChange> findComingClockChanges(Clock clock) {
  final DateTime start = _cutToMinute(clock.now());
  final Duration startOffset = clock.utcOffsetAt(start);
  final List<ClockChange> clockChanges = <ClockChange>[];
  DateTime dayStart = start;
  Duration offset = startOffset;
  for (int day = 0; day < _daysLookedAhead; day += 1) {
    final DateTime dayEnd = dayStart.add(_oneDay);
    final Duration nextOffset = clock.utcOffsetAt(dayEnd);
    if (nextOffset != offset) {
      clockChanges.add(
        ClockChange(
          at: _findChangeBetween(clock, dayStart, dayEnd),
          shiftMinutes: (nextOffset - startOffset).inMinutes,
        ),
      );
    }
    dayStart = dayEnd;
    offset = nextOffset;
  }
  return List<ClockChange>.unmodifiable(clockChanges);
}

Duration findClockShiftAt(List<ClockChange> clockChanges, DateTime moment) {
  Duration shift = Duration.zero;
  for (final ClockChange change in clockChanges) {
    if (change.at.isAfter(moment)) {
      break;
    }
    shift = Duration(minutes: change.shiftMinutes);
  }
  return shift;
}

DateTime _findChangeBetween(Clock clock, DateTime before, DateTime after) {
  final Duration earlierOffset = clock.utcOffsetAt(before);
  DateTime latestBefore = before;
  DateTime earliestAfter = after;
  while (earliestAfter.difference(latestBefore) > _oneMinute) {
    final int minutesApart = earliestAfter.difference(latestBefore).inMinutes;
    final DateTime middle = latestBefore.add(
      Duration(minutes: minutesApart ~/ 2),
    );
    if (clock.utcOffsetAt(middle) == earlierOffset) {
      latestBefore = middle;
    } else {
      earliestAfter = middle;
    }
  }
  return earliestAfter;
}

DateTime _cutToMinute(DateTime moment) {
  final DateTime utc = moment.toUtc();
  return DateTime.utc(utc.year, utc.month, utc.day, utc.hour, utc.minute);
}
