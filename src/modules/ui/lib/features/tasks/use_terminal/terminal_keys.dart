import 'package:flutter/services.dart';

const String enterSequence = '\r';
const String backspaceSequence = '\x7f';
const String _backwardTabSequence = '\x1b[Z';
const int _firstControlCode = 0x40;
const int _lastControlCode = 0x5f;

final Map<LogicalKeyboardKey, String> _sequenceByKey =
    <LogicalKeyboardKey, String>{
      LogicalKeyboardKey.enter: enterSequence,
      LogicalKeyboardKey.numpadEnter: enterSequence,
      LogicalKeyboardKey.backspace: backspaceSequence,
      LogicalKeyboardKey.tab: '\t',
      LogicalKeyboardKey.escape: '\x1b',
      LogicalKeyboardKey.arrowUp: '\x1b[A',
      LogicalKeyboardKey.arrowDown: '\x1b[B',
      LogicalKeyboardKey.arrowRight: '\x1b[C',
      LogicalKeyboardKey.arrowLeft: '\x1b[D',
      LogicalKeyboardKey.home: '\x1b[H',
      LogicalKeyboardKey.end: '\x1b[F',
      LogicalKeyboardKey.delete: '\x1b[3~',
      LogicalKeyboardKey.pageUp: '\x1b[5~',
      LogicalKeyboardKey.pageDown: '\x1b[6~',
    };

final Set<LogicalKeyboardKey> _enterKeys = <LogicalKeyboardKey>{
  LogicalKeyboardKey.enter,
  LogicalKeyboardKey.numpadEnter,
};

enum TerminalModifier { control, shift, alt, meta }

Set<TerminalModifier> readPressedModifiers(HardwareKeyboard keyboard) {
  return <TerminalModifier>{
    if (keyboard.isControlPressed) TerminalModifier.control,
    if (keyboard.isShiftPressed) TerminalModifier.shift,
    if (keyboard.isAltPressed) TerminalModifier.alt,
    if (keyboard.isMetaPressed) TerminalModifier.meta,
  };
}

String? encodeTerminalKey({
  required LogicalKeyboardKey key,
  required Set<TerminalModifier> modifiers,
  required TargetPlatform platform,
}) {
  final bool belongsToTheApp =
      modifiers.contains(TerminalModifier.meta) ||
      modifiers.contains(TerminalModifier.alt);
  if (belongsToTheApp) {
    return null;
  }
  if (modifiers.contains(TerminalModifier.control)) {
    return _encodeControlKey(key, modifiers, platform);
  }
  final bool isShiftPressed = modifiers.contains(TerminalModifier.shift);
  if (key == LogicalKeyboardKey.tab && isShiftPressed) {
    return _backwardTabSequence;
  }
  final bool arrivesAsText =
      platform == TargetPlatform.linux && _enterKeys.contains(key);
  return arrivesAsText ? null : _sequenceByKey[key];
}

String? _encodeControlKey(
  LogicalKeyboardKey key,
  Set<TerminalModifier> modifiers,
  TargetPlatform platform,
) {
  final bool pastes = key == LogicalKeyboardKey.keyV && !_isApple(platform);
  if (pastes || modifiers.contains(TerminalModifier.shift)) {
    return null;
  }
  final String label = key.keyLabel.toUpperCase();
  if (label.length != 1) {
    return _sequenceByKey[key];
  }
  final int code = label.codeUnitAt(0);
  if (code < _firstControlCode || code > _lastControlCode) {
    return null;
  }
  return String.fromCharCode(code - _firstControlCode);
}

bool _isApple(TargetPlatform platform) {
  return platform == TargetPlatform.macOS || platform == TargetPlatform.iOS;
}
