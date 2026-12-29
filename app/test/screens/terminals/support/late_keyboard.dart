import 'dart:math';

import 'package:agent_orchestration/screens/terminals/terminal_keys.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

const String eraseMark = '\u{200b}';
const int _testClient = -1;
const String _setText = 'TextInput.setEditingState';
const String _changeText = 'TextInputClient.updateEditingStateWithDeltas';

/// The text buffer of a system that applies what the app sets only later.
final class LateKeyboard {
  LateKeyboard(this._tester, this._random) {
    _readCallCount = _tester.testTextInput.log.length;
  }

  final WidgetTester _tester;
  final Random _random;
  final List<String> _waitingTexts = <String>[];
  String _buffer = eraseMark;
  late int _readCallCount;

  Future<String> type(String letters) async {
    _applyWaitingTexts();
    await _change(start: _buffer.length, end: _buffer.length, text: letters);
    return letters;
  }

  Future<String> compose(String letters, String finished) async {
    _applyWaitingTexts();
    final int start = _buffer.length;
    await _change(start: start, end: start, text: letters, composes: true);
    await _change(start: start, end: _buffer.length, text: finished);
    return finished;
  }

  Future<String> erase() async {
    _applyWaitingTexts();
    if (_buffer.isEmpty) {
      return '';
    }
    await _change(start: _buffer.length - 1, end: _buffer.length, text: '');
    return backspaceSequence;
  }

  void _applyWaitingTexts() {
    while (_waitingTexts.isNotEmpty && _random.nextBool()) {
      _buffer = _waitingTexts.removeAt(0);
    }
  }

  Future<void> _change({
    required int start,
    required int end,
    required String text,
    bool composes = false,
  }) async {
    final String oldText = _buffer;
    _buffer = oldText.replaceRange(start, end, text);
    final Map<String, Object?> delta = <String, Object?>{
      'oldText': oldText,
      'deltaText': text,
      'deltaStart': start,
      'deltaEnd': end,
      'selectionBase': _buffer.length,
      'selectionExtent': _buffer.length,
      'composingBase': composes ? start : -1,
      'composingExtent': composes ? _buffer.length : -1,
    };
    final ByteData change = SystemChannels.textInput.codec.encodeMethodCall(
      MethodCall(_changeText, <Object?>[
        _testClient,
        <String, Object?>{
          'deltas': <Object?>[delta],
        },
      ]),
    );
    await _tester.binding.defaultBinaryMessenger.handlePlatformMessage(
      SystemChannels.textInput.name,
      change,
      null,
    );
    _readSetTexts();
  }

  void _readSetTexts() {
    final List<MethodCall> calls = _tester.testTextInput.log;
    for (final MethodCall call in calls.skip(_readCallCount)) {
      if (call.method == _setText) {
        final Map<Object?, Object?> value =
            call.arguments as Map<Object?, Object?>;
        _waitingTexts.add(value['text']! as String);
      }
    }
    _readCallCount = calls.length;
  }
}
