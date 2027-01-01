import 'dart:math';

import 'package:agent_orchestration/shared/data/clock.dart';

import '../shared/bridge/support/random_moments.dart';

const int _mostOffsetChanges = 12;
const int _fewestDaysBetweenChanges = 3;
const int _mostExtraDaysBetween = 250;
const int _minutesPerQuarter = 15;
const int _widestShiftInQuarters = 8;

typedef OffsetChange = ({DateTime at, Duration offset});

final class ZoneClock implements Clock {
  const ZoneClock({
    required this.moment,
    required this.startOffset,
    required this.offsetChanges,
  });

  final DateTime moment;
  final Duration startOffset;
  final List<OffsetChange> offsetChanges;

  ZoneClock movedTo(DateTime nextMoment) {
    return ZoneClock(
      moment: nextMoment,
      startOffset: startOffset,
      offsetChanges: offsetChanges,
    );
  }

  @override
  DateTime now() => moment;

  @override
  Duration utcOffsetAt(DateTime moment) {
    Duration offset = startOffset;
    for (final OffsetChange change in offsetChanges) {
      if (!change.at.isAfter(moment)) {
        offset = change.offset;
      }
    }
    return offset;
  }
}

ZoneClock randomZoneClock(Random random) {
  final DateTime now = randomPreciseUtcMoment(random);
  final Duration startOffset = Duration(minutes: randomOffsetMinutes(random));
  final List<OffsetChange> offsetChanges = <OffsetChange>[];
  DateTime at = DateTime.utc(now.year, now.month, now.day, now.hour);
  Duration offset = startOffset;
  final int changeCount = random.nextInt(_mostOffsetChanges + 1);
  for (int count = 0; count < changeCount; count += 1) {
    at = at.add(
      Duration(
        days:
            _fewestDaysBetweenChanges + random.nextInt(_mostExtraDaysBetween),
        minutes: random.nextInt(Duration.minutesPerDay),
      ),
    );
    final int quarters = 1 + random.nextInt(_widestShiftInQuarters);
    final Duration shift = Duration(minutes: quarters * _minutesPerQuarter);
    offset = random.nextBool() ? offset + shift : offset - shift;
    offsetChanges.add((at: at, offset: offset));
  }
  return ZoneClock(
    moment: now,
    startOffset: startOffset,
    offsetChanges: offsetChanges,
  );
}
