import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_time_zone.dart';

const String _scheduleField = 'schedule';
const String _utcDescriptionField = 'schedule_description';
const String _momentField = 'at';
const String _momentFieldEnding = '_at';
const int _minutePrecisionLength = 16;

Object? showTimesInLocalTime(Object? reply, {required Duration utcOffset}) {
  if (reply is List<Object?>) {
    return <Object?>[
      for (final Object? entry in reply)
        showTimesInLocalTime(entry, utcOffset: utcOffset),
    ];
  }
  if (reply is! Map<String, Object?>) {
    return reply;
  }
  return <String, Object?>{
    for (final MapEntry<String, Object?> field in reply.entries)
      if (field.key != _utcDescriptionField)
        field.key: _showFieldInLocalTime(field, utcOffset),
  };
}

Object? _showFieldInLocalTime(
  MapEntry<String, Object?> field,
  Duration utcOffset,
) {
  final Object? value = field.value;
  if (field.key == _scheduleField && value != null) {
    final Schedule localSchedule = convertScheduleFromUtc(
      decodeSchedule(value),
      utcOffset: utcOffset,
    );
    return encodeSchedule(localSchedule);
  }
  if (_holdsMoment(field.key) && value is String) {
    return _describeLocalMoment(value, utcOffset);
  }
  return showTimesInLocalTime(value, utcOffset: utcOffset);
}

bool _holdsMoment(String fieldName) {
  return fieldName == _momentField || fieldName.endsWith(_momentFieldEnding);
}

String _describeLocalMoment(String utcMoment, Duration utcOffset) {
  final DateTime localMoment = DateTime.parse(utcMoment).add(utcOffset);
  return localMoment.toIso8601String().substring(0, _minutePrecisionLength);
}
