import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_local_times.dart';
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_time_zone.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_schedules.dart';

const int _earliestOffsetInQuarters = -48;
const int _offsetSpanInQuarters = 105;
const int _minutesPerQuarter = 15;
const int _minuteTextLength = 16;

typedef _TimedReply = ({Map<String, Object?> utc, Map<String, Object?> local});

Duration _randomUtcOffset(Random random) {
  final int quarters =
      _earliestOffsetInQuarters + random.nextInt(_offsetSpanInQuarters);
  return Duration(minutes: quarters * _minutesPerQuarter);
}

_TimedReply _randomTimedReply(Random random, Duration utcOffset) {
  final DateTime localMoment = randomUtcMoment(random);
  final String utcText = localMoment.subtract(utcOffset).toIso8601String();
  final String localText = localMoment.toIso8601String().substring(
    0,
    _minuteTextLength,
  );
  final Schedule localSchedule = randomSchedule(random);
  final Schedule utcSchedule = convertScheduleToUtc(
    localSchedule,
    utcOffset: utcOffset,
  );
  final Map<String, Object?> timeless = <String, Object?>{
    'title': randomText(random),
    'format': utcText,
    'finished_at': null,
    'count': random.nextInt(100),
  };
  return (
    utc: <String, Object?>{
      ...timeless,
      'at': utcText,
      'started_at': utcText,
      'schedule': encodeSchedule(utcSchedule),
      'schedule_description': randomText(random),
    },
    local: <String, Object?>{
      ...timeless,
      'at': localText,
      'started_at': localText,
      'schedule': encodeSchedule(localSchedule),
    },
  );
}

void main() {
  test('test_show_times_in_local_time_property_shifts_only_times', () {
    final Random random = seededRandom(88251);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Duration utcOffset = _randomUtcOffset(random);
      final _TimedReply reply = _randomTimedReply(random, utcOffset);

      expect(
        showTimesInLocalTime(reply.utc, utcOffset: utcOffset),
        reply.local,
      );
    }
  });

  test('test_show_times_in_local_time_property_reaches_nested_times', () {
    final Random random = seededRandom(88252);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Duration utcOffset = _randomUtcOffset(random);
      final _TimedReply first = _randomTimedReply(random, utcOffset);
      final _TimedReply second = _randomTimedReply(random, utcOffset);
      final String text = randomText(random);

      final Object? shown = showTimesInLocalTime(<String, Object?>{
        'schedule': null,
        'at': first.utc,
        'jobs': <Object?>[second.utc, text, null, i],
      }, utcOffset: utcOffset);

      expect(shown, <String, Object?>{
        'schedule': null,
        'at': first.local,
        'jobs': <Object?>[second.local, text, null, i],
      });
    }
  });
}
