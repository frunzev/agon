import 'package:agent_orchestration/shared/data/clock.dart';

final class FixedClock implements Clock {
  const FixedClock(this.moment);

  final DateTime moment;

  @override
  DateTime now() => moment;

  @override
  Duration utcOffsetAt(DateTime moment) => this.moment.timeZoneOffset;
}
