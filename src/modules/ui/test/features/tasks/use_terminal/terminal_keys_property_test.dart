import 'dart:math';

import 'package:agent_orchestration/features/tasks/use_terminal/terminal_keys.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _controlMask = 0x1f;
const String _escape = '\x1b';
const List<LogicalKeyboardKey> _letters = <LogicalKeyboardKey>[
  LogicalKeyboardKey.keyA,
  LogicalKeyboardKey.keyC,
  LogicalKeyboardKey.keyD,
  LogicalKeyboardKey.keyL,
  LogicalKeyboardKey.keyR,
  LogicalKeyboardKey.keyU,
  LogicalKeyboardKey.keyW,
  LogicalKeyboardKey.keyZ,
];
const List<LogicalKeyboardKey> _movingKeys = <LogicalKeyboardKey>[
  LogicalKeyboardKey.arrowUp,
  LogicalKeyboardKey.arrowDown,
  LogicalKeyboardKey.arrowRight,
  LogicalKeyboardKey.arrowLeft,
  LogicalKeyboardKey.home,
  LogicalKeyboardKey.end,
  LogicalKeyboardKey.delete,
  LogicalKeyboardKey.pageUp,
  LogicalKeyboardKey.pageDown,
];
const List<LogicalKeyboardKey> _enterKeys = <LogicalKeyboardKey>[
  LogicalKeyboardKey.enter,
  LogicalKeyboardKey.numpadEnter,
];
const List<LogicalKeyboardKey> _keysWithoutControlCode = <LogicalKeyboardKey>[
  LogicalKeyboardKey.digit0,
  LogicalKeyboardKey.digit9,
  LogicalKeyboardKey.minus,
  LogicalKeyboardKey.braceLeft,
  LogicalKeyboardKey.bar,
];
const Map<TerminalModifier, LogicalKeyboardKey> _modifierKeys =
    <TerminalModifier, LogicalKeyboardKey>{
      TerminalModifier.control: LogicalKeyboardKey.controlLeft,
      TerminalModifier.shift: LogicalKeyboardKey.shiftLeft,
      TerminalModifier.alt: LogicalKeyboardKey.altLeft,
      TerminalModifier.meta: LogicalKeyboardKey.metaLeft,
    };

Set<TerminalModifier> _randomModifiers(Random random) {
  return <TerminalModifier>{
    for (final TerminalModifier modifier in TerminalModifier.values)
      if (random.nextBool()) modifier,
  };
}

void main() {
  test('test_encode_terminal_key_property_control_letters_are_codes', () {
    final Random random = seededRandom(66201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final LogicalKeyboardKey letter = pickOne(random, _letters);
      final String? sent = encodeTerminalKey(
        key: letter,
        modifiers: const <TerminalModifier>{TerminalModifier.control},
        platform: pickOne(random, TargetPlatform.values),
      );

      final int letterCode = letter.keyLabel.codeUnitAt(0);
      expect(sent!.codeUnits, <int>[letterCode & _controlMask]);
    }
  });

  test('test_encode_terminal_key_property_app_shortcuts_stay_in_the_app', () {
    final Random random = seededRandom(66202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Set<TerminalModifier> modifiers = _randomModifiers(random)
        ..add(
          pickOne(random, <TerminalModifier>[
            TerminalModifier.alt,
            TerminalModifier.meta,
          ]),
        );

      final String? sent = encodeTerminalKey(
        key: pickOne(random, <LogicalKeyboardKey>[
          ..._letters,
          ..._movingKeys,
        ]),
        modifiers: modifiers,
        platform: pickOne(random, TargetPlatform.values),
      );
      expect(sent, isNull);
    }
  });

  test('test_encode_terminal_key_property_moving_keys_differ', () {
    for (final TargetPlatform platform in TargetPlatform.values) {
      final Set<String> sequences = <String>{
        for (final LogicalKeyboardKey key in _movingKeys)
          encodeTerminalKey(
            key: key,
            modifiers: const <TerminalModifier>{},
            platform: platform,
          )!,
      };

      expect(sequences, hasLength(_movingKeys.length));
      expect(sequences, everyElement(startsWith(_escape)));
    }
  });

  test('test_encode_terminal_key_property_enter_never_overtakes_letters', () {
    final Random random = seededRandom(66206);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TargetPlatform platform = pickOne(random, TargetPlatform.values);
      final bool bringsKeysBeforeLetters = platform == TargetPlatform.linux;
      final String? sent = encodeTerminalKey(
        key: pickOne(random, _enterKeys),
        modifiers: <TerminalModifier>{
          if (random.nextBool()) TerminalModifier.shift,
        },
        platform: platform,
      );

      expect(sent, bringsKeysBeforeLetters ? isNull : enterSequence);
    }
  });

  test('test_encode_terminal_key_property_shift_turns_tab_backward', () {
    for (final TargetPlatform platform in TargetPlatform.values) {
      final String? backward = encodeTerminalKey(
        key: LogicalKeyboardKey.tab,
        modifiers: const <TerminalModifier>{TerminalModifier.shift},
        platform: platform,
      );
      final String? forward = encodeTerminalKey(
        key: LogicalKeyboardKey.tab,
        modifiers: const <TerminalModifier>{},
        platform: platform,
      );

      expect(backward, '$_escape[Z');
      expect(forward, '\t');
    }
  });

  test('test_encode_terminal_key_property_control_keeps_moving_keys', () {
    final Random random = seededRandom(66204);

    for (int i = 0; i < propertyIterations; i += 1) {
      final LogicalKeyboardKey key = pickOne(random, _movingKeys);
      final TargetPlatform platform = pickOne(random, TargetPlatform.values);

      expect(
        encodeTerminalKey(
          key: key,
          modifiers: const <TerminalModifier>{TerminalModifier.control},
          platform: platform,
        ),
        encodeTerminalKey(
          key: key,
          modifiers: const <TerminalModifier>{},
          platform: platform,
        ),
      );
    }
  });

  test('test_encode_terminal_key_property_keys_without_a_code_send_none', () {
    final Random random = seededRandom(66205);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String? sent = encodeTerminalKey(
        key: pickOne(random, _keysWithoutControlCode),
        modifiers: const <TerminalModifier>{TerminalModifier.control},
        platform: pickOne(random, TargetPlatform.values),
      );

      expect(sent, isNull);
    }
  });

  test('test_encode_terminal_key_property_plain_letters_are_typed', () {
    for (final LogicalKeyboardKey letter in _letters) {
      final String? sent = encodeTerminalKey(
        key: letter,
        modifiers: const <TerminalModifier>{TerminalModifier.shift},
        platform: TargetPlatform.linux,
      );
      expect(sent, isNull);
    }
  });

  test('test_encode_terminal_key_property_paste_keeps_its_shortcut', () {
    for (final TargetPlatform platform in TargetPlatform.values) {
      final bool isApple =
          platform == TargetPlatform.macOS || platform == TargetPlatform.iOS;
      final String? sent = encodeTerminalKey(
        key: LogicalKeyboardKey.keyV,
        modifiers: const <TerminalModifier>{TerminalModifier.control},
        platform: platform,
      );
      expect(sent != null, isApple);
    }
  });

  testWidgets('test_read_pressed_modifiers_property_reads_what_is_held', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66203);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Set<TerminalModifier> held = _randomModifiers(random);
      for (final TerminalModifier modifier in held) {
        await tester.sendKeyDownEvent(_modifierKeys[modifier]!);
      }

      expect(readPressedModifiers(HardwareKeyboard.instance), held);
      for (final TerminalModifier modifier in held) {
        await tester.sendKeyUpEvent(_modifierKeys[modifier]!);
      }
    }
  });
}
