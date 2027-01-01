abstract interface class Clock {
  DateTime now();

  Duration utcOffsetAt(DateTime moment);
}

final class SystemClock implements Clock {
  const SystemClock();

  @override
  DateTime now() => DateTime.now();

  @override
  Duration utcOffsetAt(DateTime moment) => moment.toLocal().timeZoneOffset;
}
