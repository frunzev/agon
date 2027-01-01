import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_time_zone.dart';

const String _scheduleField = 'schedule';
const String _utcDescriptionField = 'schedule_description';
const String _momentField = 'at';
const String _momentFieldEnding = '_at';
const int _minutePrecisionLength = 16;

Object? showTimesInLocalTime(Object? reply, Clock clock) {
  if (reply is List<Object?>) {
    return <Object?>[
      for (final Object? entry in reply) showTimesInLocalTime(entry, clock),
    ];
  }
  if (reply is! Map<String, Object?>) {
    return reply;
  }
  return <String, Object?>{
    for (final MapEntry<String, Object?> field in reply.entries)
      if (field.key != _utcDescriptionField)
        field.key: _showFieldInLocalTime(field, clock),
  };
}

Object? _showFieldInLocalTime(MapEntry<String, Object?> field, Clock clock) {
  final Object? value = field.value;
  if (field.key == _scheduleField && value != null) {
    final Schedule localSchedule = readScheduleInLocalTime(
      decodeSchedule(value),
      clock,
    );
    return encodeSchedule(localSchedule);
  }
  if (_holdsMoment(field.key) && value is String) {
    return _describeLocalMoment(value, clock);
  }
  return showTimesInLocalTime(value, clock);
}

bool _holdsMoment(String fieldName) {
  return fieldName == _momentField || fieldName.endsWith(_momentFieldEnding);
}

String _describeLocalMoment(String utcText, Clock clock) {
  final DateTime utcMoment = DateTime.parse(utcText).toUtc();
  final DateTime localMoment = utcMoment.add(clock.utcOffsetAt(utcMoment));
  return localMoment.toIso8601String().substring(0, _minutePrecisionLength);
}
