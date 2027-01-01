export 'package:agent_orchestration/shared/data/models/wire_named.dart'
    show WireNamed, decodeWireName;

typedef JsonObject = Map<String, Object?>;

typedef JsonValueDecoder<Value> = Value Function(Object? json);
typedef JsonValueEncoder<Value> = Object? Function(Value value);

const int _largestByte = 255;
const int _farthestYear = 262143;
const int _leapSecond = 60;

final RegExp _rfc3339Moment = RegExp(
  r'^(?<year>-?\d{4}|[+-]\d{5,6})-(?<month>\d{2})-(?<day>\d{2})[Tt]'
  r'(?<hour>\d{2}):(?<minute>\d{2}):(?<second>\d{2})(?:\.\d+)?'
  r'(?:[Zz]|[+-](?<offsetHours>\d{2}):(?<offsetMinutes>\d{2}))$',
);

abstract interface class JsonEncodable {
  Object? toJson();
}

JsonObject decodeObject(Object? json) {
  if (json is Map<String, Object?>) {
    return json;
  }
  throw FormatException('expected a JSON object, found $json');
}

String decodeText(Object? json) {
  if (json is String) {
    return json;
  }
  throw FormatException('expected text, found $json');
}

int decodeInteger(Object? json) {
  if (json is int) {
    return json;
  }
  throw FormatException('expected a whole number, found $json');
}

int decodeCount(Object? json) {
  final int wholeNumber = decodeInteger(json);
  if (wholeNumber < 0) {
    throw FormatException('expected a count of zero or more, found $json');
  }
  return wholeNumber;
}

int decodeByte(Object? json) {
  final int wholeNumber = decodeInteger(json);
  if (wholeNumber < 0 || wholeNumber > _largestByte) {
    throw FormatException('expected a byte from 0 to 255, found $json');
  }
  return wholeNumber;
}

double decodeNumber(Object? json) {
  if (json is num && json.isFinite) {
    return json.toDouble();
  }
  throw FormatException('expected a finite number, found $json');
}

bool decodeFlag(Object? json) {
  if (json is bool) {
    return json;
  }
  throw FormatException('expected true or false, found $json');
}

DateTime decodeMoment(Object? json) {
  final String text = decodeText(json);
  final RegExpMatch? parts = _rfc3339Moment.firstMatch(text);
  if (parts == null || !_hasRealCalendarParts(parts)) {
    throw FormatException('expected an RFC 3339 moment, found $text');
  }
  return DateTime.parse(text);
}

bool _hasRealCalendarParts(RegExpMatch parts) {
  final int year = int.parse(parts.namedGroup('year')!);
  final int month = int.parse(parts.namedGroup('month')!);
  final int day = int.parse(parts.namedGroup('day')!);
  final int hour = int.parse(parts.namedGroup('hour')!);
  final int minute = int.parse(parts.namedGroup('minute')!);
  final int second = int.parse(parts.namedGroup('second')!);
  final int offsetHours = int.parse(parts.namedGroup('offsetHours') ?? '0');
  final int offsetMinutes = int.parse(
    parts.namedGroup('offsetMinutes') ?? '0',
  );

  if (year.abs() > _farthestYear) {
    return false;
  }

  final bool isRealMonth = month >= 1 && month <= DateTime.monthsPerYear;
  final int daysInMonth = DateTime.utc(year, month + 1, 0).day;
  final bool isRealDay = day >= 1 && day <= daysInMonth;
  final bool isRealTime =
      hour < Duration.hoursPerDay &&
      minute < Duration.minutesPerHour &&
      second <= _leapSecond;
  final bool isRealOffset =
      offsetHours < Duration.hoursPerDay &&
      offsetMinutes < Duration.minutesPerHour;
  return isRealMonth && isRealDay && isRealTime && isRealOffset;
}

String encodeMoment(DateTime moment) {
  return moment.toUtc().toIso8601String();
}

String? encodeOptionalMoment(DateTime? moment) {
  if (moment == null) {
    return null;
  }
  return encodeMoment(moment);
}

void decodeNothing(Object? json) {
  if (json != null) {
    throw FormatException('expected null, found $json');
  }
}

List<Value> decodeList<Value>(
  Object? json,
  JsonValueDecoder<Value> decodeElement,
) {
  if (json is! List<Object?>) {
    throw FormatException('expected a JSON list, found $json');
  }
  final List<Value> values = <Value>[];
  for (final Object? element in json) {
    values.add(decodeElement(element));
  }
  return List<Value>.unmodifiable(values);
}

List<Object?> encodeEach<Value>(
  List<Value> values,
  JsonValueEncoder<Value> encode,
) {
  final List<Object?> encodedValues = <Object?>[];
  for (final Value value in values) {
    encodedValues.add(encode(value));
  }
  return encodedValues;
}

List<Object?> encodeList(List<JsonEncodable> values) {
  return encodeEach<JsonEncodable>(values, _encodeEncodable);
}

Object? _encodeEncodable(JsonEncodable value) => value.toJson();

Value readField<Value>(
  JsonObject fields,
  String field,
  JsonValueDecoder<Value> decodeValue,
) {
  final Object? json = _readPresentField(fields, field);
  return decodeValue(json);
}

Value? readOptionalField<Value>(
  JsonObject fields,
  String field,
  JsonValueDecoder<Value> decodeValue,
) {
  final Object? json = fields[field];
  if (json == null) {
    return null;
  }
  return decodeValue(json);
}

List<Value> readListField<Value>(
  JsonObject fields,
  String field,
  JsonValueDecoder<Value> decodeElement,
) {
  final Object? json = _readPresentField(fields, field);
  return decodeList(json, decodeElement);
}

List<Value> readListFieldWhenPresent<Value>(
  JsonObject fields,
  String field,
  JsonValueDecoder<Value> decodeElement,
) {
  if (!fields.containsKey(field)) {
    return List<Value>.unmodifiable(<Value>[]);
  }
  return decodeList(fields[field], decodeElement);
}

Object? _readPresentField(JsonObject fields, String field) {
  if (!fields.containsKey(field)) {
    throw FormatException('the field $field is missing');
  }
  return fields[field];
}
