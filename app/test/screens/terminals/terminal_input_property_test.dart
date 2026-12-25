import 'dart:math';

import 'package:agent_orchestration/screens/terminals/terminal_input.dart';
import 'package:agent_orchestration/screens/terminals/terminal_keys.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const String _eraseMark = '\u{200b}';

void main() {
  test('test_encode_typed_text_property_sends_what_was_typed', () {
    final Random random = seededRandom(66301);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String firstLine = randomText(random);
      final String secondLine = randomText(random);
      final String lineBreak = pickOne(random, const <String>['\n', '\r\n']);

      expect(
        encodeTypedText('$_eraseMark$firstLine$lineBreak$secondLine'),
        '$firstLine$enterSequence$secondLine',
      );
    }
    expect(encodeTypedText(''), backspaceSequence);
  });

  testWidgets('test_terminal_input_property_text_and_keys_arrive_in_order', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(66302);
    final List<String> typed = <String>[];
    await tester.pumpWidget(
      wrapInApp(TerminalInput(onTyped: typed.add), platform: desktopPlatform),
    );
    await tester.pump();

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      typed.clear();
      final String text = 'a${randomText(random)}';
      tester.testTextInput.enterText('$_eraseMark$text');
      await tester.sendKeyEvent(LogicalKeyboardKey.enter);

      expect(typed, <String>[text, enterSequence]);
    }
  });

  testWidgets('test_start_typing_property_typing_comes_back', (
    WidgetTester tester,
  ) async {
    final List<String> typed = <String>[];
    final GlobalKey<TerminalInputState> input =
        GlobalKey<TerminalInputState>();
    await tester.pumpWidget(
      wrapInApp(
        TerminalInput(key: input, onTyped: typed.add),
        platform: phonePlatform,
      ),
    );

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      FocusManager.instance.primaryFocus?.unfocus();
      await tester.pump();
      input.currentState!.startTyping();
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.arrowUp);

      expect(typed, hasLength(i + 1));
    }
  });
}
