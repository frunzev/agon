import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/desktop/desktop_keys.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';

final RegExp _applicationName = RegExp(
  r"^[\p{L}\p{N}][\p{L}\p{N}\p{M} .,+&()'’_-]*$",
  unicode: true,
);
final RegExp _controlCharacter = RegExp(r'[\x00-\x09\x0B-\x1F\x7F]');

OpenApplication readOpenApplication(JsonObject arguments) {
  final String name = readField(arguments, 'name', decodeText);
  if (!_applicationName.hasMatch(name)) {
    throw const FormatException('name must be the plain name of an app');
  }
  return OpenApplication(name: name, purpose: _readPurpose(arguments));
}

MovePointer readMovePointer(JsonObject arguments) {
  return MovePointer(
    point: _readPoint(arguments),
    purpose: _readPurpose(arguments),
  );
}

Click readClick(JsonObject arguments) {
  return Click(point: _readPoint(arguments), purpose: _readPurpose(arguments));
}

Scroll readScroll(JsonObject arguments) {
  return Scroll(
    point: _readPoint(arguments),
    lines: readField(arguments, 'lines', decodeInteger),
    purpose: _readPurpose(arguments),
  );
}

TypeText readTypeText(JsonObject arguments) {
  final String text = readField(arguments, 'text', decodeText);
  if (text.isEmpty) {
    throw const FormatException('text must not be empty');
  }
  if (_controlCharacter.hasMatch(text)) {
    throw const FormatException(
      'text may hold no control characters: use press_keys for tab',
    );
  }
  return TypeText(text: text, purpose: _readPurpose(arguments));
}

PressKeys readPressKeys(JsonObject arguments) {
  final List<String> keys = readListField(arguments, 'keys', _decodeKey);
  final Set<String> pressedKeys = keys.toSet().difference(modifierKeys);
  if (pressedKeys.length != 1) {
    throw const FormatException(
      'keys must hold one key, and may hold modifiers before it',
    );
  }
  return PressKeys(keys: keys, purpose: _readPurpose(arguments));
}

StepPurpose _readPurpose(JsonObject arguments) {
  return readField(arguments, 'purpose', StepPurpose.decode);
}

ScreenPoint _readPoint(JsonObject arguments) {
  return ScreenPoint(
    horizontal: readField(arguments, 'x', decodeCount),
    vertical: readField(arguments, 'y', decodeCount),
  );
}

String _decodeKey(Object? json) {
  final String key = decodeText(json);
  if (!isKnownKey(key)) {
    throw FormatException('there is no key $key');
  }
  return key;
}
