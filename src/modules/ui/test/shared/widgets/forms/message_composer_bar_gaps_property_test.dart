import 'dart:math';

import 'package:agent_orchestration/shared/widgets/forms/message_composer_bar.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_width_pages.dart';

const Key _contextKey = ValueKey<String>('context');
const Key _messageKey = ValueKey<String>('message');
const Key _addKey = ValueKey<String>('add');
const Key _settingKey = ValueKey<String>('setting');
const Key _microphoneKey = ValueKey<String>('microphone');
const Key _sendKey = ValueKey<String>('send');
const double _partGap = 4;
const double _messageInset = 8;
const double _boxInset = 9;
const double _tolerance = 0.5;

SizedBox _buildPart(Random random, Key key) {
  return SizedBox(
    key: key,
    width: 20 + random.nextInt(20).toDouble(),
    height: 20 + random.nextInt(20).toDouble(),
  );
}

void main() {
  testWidgets(
    'test_message_composer_bar_property_parts_stand_as_on_the_page',
    (WidgetTester tester) async {
      final Random random = seededRandom(270211);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await pumpAtRandomWidth(
          tester,
          random,
          child: MessageComposerBar(
            contextRow: _buildPart(random, _contextKey),
            messageField: _buildPart(random, _messageKey),
            addButton: _buildPart(random, _addKey),
            settings: <Widget>[_buildPart(random, _settingKey)],
            microphoneButton: _buildPart(random, _microphoneKey),
            sendButton: _buildPart(random, _sendKey),
          ),
        );

        final Rect bar = tester.getRect(find.byType(MessageComposerBar));
        final Rect context = tester.getRect(find.byKey(_contextKey));
        final Rect message = tester.getRect(find.byKey(_messageKey));
        final Rect add = tester.getRect(find.byKey(_addKey));
        final Rect setting = tester.getRect(find.byKey(_settingKey));
        final Rect settings = tester.getRect(
          find.byType(SingleChildScrollView).last,
        );
        final Rect microphone = tester.getRect(find.byKey(_microphoneKey));
        final Rect send = tester.getRect(find.byKey(_sendKey));
        final Matcher isOneGap = closeTo(_partGap, _tolerance);
        final Matcher isOneInset = closeTo(_messageInset, _tolerance);
        final Matcher isGapAndInset = closeTo(
          _partGap + _messageInset,
          _tolerance,
        );
        final double lowestTop = <double>[
          add.top,
          settings.top,
          microphone.top,
          send.top,
        ].reduce(min);

        expect(message.left - bar.left - _boxInset, isOneInset);
        expect(message.top - context.bottom, isGapAndInset);
        expect(lowestTop - message.bottom, isGapAndInset);
        expect(setting.left - add.right, isOneGap);
        expect(microphone.left - settings.right, isOneGap);
        expect(send.left - microphone.right, isOneGap);
      }
    },
  );
}
