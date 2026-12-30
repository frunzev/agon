import 'dart:math';

import 'package:agent_orchestration/shared/widgets/forms/message_composer_bar.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const Key _messageFieldKey = ValueKey<String>('message field');
const Key _sendButtonKey = ValueKey<String>('send button');
const Key _contextRowKey = ValueKey<String>('context row');
const int _mostSettings = 5;

void main() {
  testWidgets('test_message_composer_bar_property_everything_stays_inside', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1193201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int settingCount = random.nextInt(_mostSettings);
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: MessageComposerBar(
          contextRow: const Text('Agon sees Tasks', key: _contextRowKey),
          messageField: Text(randomWordPhrase(random), key: _messageFieldKey),
          settings: <Widget>[
            for (int setting = 0; setting < settingCount; setting += 1)
              Text('Setting $setting'),
          ],
          sendButton: const Text('Send', key: _sendButtonKey),
        ),
      );

      final Rect contextBox = tester.getRect(find.byKey(_contextRowKey));
      final Rect fieldBox = tester.getRect(find.byKey(_messageFieldKey));
      final Rect buttonBox = tester.getRect(find.byKey(_sendButtonKey));
      final Rect barBox = tester.getRect(find.byType(MessageComposerBar));

      expect(tester.takeException(), isNull);
      expect(contextBox.bottom, lessThanOrEqualTo(fieldBox.top));
      expect(fieldBox.bottom, lessThanOrEqualTo(buttonBox.top));
      expect(buttonBox.right, lessThan(barBox.right));
      final Rect settingsBox = tester.getRect(
        find.descendant(
          of: find.byType(MessageComposerBar),
          matching: find.byType(SingleChildScrollView),
        ),
      );
      expect(settingsBox.right, lessThan(buttonBox.left));
      for (int setting = 0; setting < settingCount; setting += 1) {
        final Rect settingBox = tester.getRect(find.text('Setting $setting'));
        expect(settingBox.top, greaterThanOrEqualTo(fieldBox.bottom));
        expect(settingBox.bottom, lessThan(barBox.bottom));
      }
    }
  });
}
