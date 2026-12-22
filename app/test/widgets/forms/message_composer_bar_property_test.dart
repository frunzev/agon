import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/widgets/forms/message_composer_bar.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const Key _messageFieldKey = ValueKey<String>('message field');
const Key _sendButtonKey = ValueKey<String>('send button');

void main() {
  testWidgets('test_message_composer_bar_property_field_fills_the_row_'
      'before_the_send_button', (WidgetTester tester) async {
    final Random random = seededRandom(1193201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomWidth(
        random,
        least: narrowestWidth,
        most: widestWidth,
      );
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: MessageComposerBar(
          messageField: Text(randomWordPhrase(random), key: _messageFieldKey),
          sendButton: Text(randomWordPhrase(random), key: _sendButtonKey),
        ),
      );

      final Rect fieldBox = tester.getRect(find.byKey(_messageFieldKey));
      final Rect buttonBox = tester.getRect(find.byKey(_sendButtonKey));
      final Rect barBox = tester.getRect(find.byType(MessageComposerBar));

      expect(tester.takeException(), isNull);
      expect(fieldBox.left, barBox.left);
      expect(buttonBox.right, barBox.right);
      expect(fieldBox.right, lessThan(buttonBox.left));
    }
  });
}
