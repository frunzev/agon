import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/channel_system_notifications.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const MethodChannel _channel = MethodChannel('test/system_notifications');

typedef _SentCall = ({String method, Object? arguments});

TestDefaultBinaryMessenger get _messenger {
  return TestDefaultBinaryMessengerBinding.instance.defaultBinaryMessenger;
}

Future<ByteData?> _callFromNativeSide(MethodCall call) {
  return _messenger.handlePlatformMessage(
    _channel.name,
    _channel.codec.encodeMethodCall(call),
    null,
  );
}

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  test('test_show_property_sends_each_notice_and_withdrawal', () async {
    final Random random = seededRandom(88301);
    final List<_SentCall> sentCalls = <_SentCall>[];
    _messenger.setMockMethodCallHandler(_channel, (MethodCall call) async {
      sentCalls.add((method: call.method, arguments: call.arguments));
      return null;
    });
    addTearDown(() => _messenger.setMockMethodCallHandler(_channel, null));
    final ChannelSystemNotifications notifications =
        ChannelSystemNotifications(channel: _channel);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String identifier = randomText(random);
      final String text = randomText(random);
      sentCalls.clear();

      await notifications.show(identifier: identifier, text: text);
      await notifications.withdraw(identifier);

      expect(sentCalls.map((_SentCall call) => call.method).toList(), <String>[
        showNotificationMethod,
        withdrawNotificationMethod,
      ]);
      expect(sentCalls.first.arguments, <String, Object>{
        notificationIdentifierArgument: identifier,
        notificationTextArgument: text,
      });
      expect(sentCalls.last.arguments, <String, Object>{
        notificationIdentifierArgument: identifier,
      });
    }
  });

  test('test_opened_identifiers_property_each_start_hears_openings_'
      'in_order', () async {
    final Random random = seededRandom(88302);
    final ChannelSystemNotifications notifications =
        ChannelSystemNotifications(channel: _channel);
    final List<String> openedIdentifiers = <String>[
      for (int i = 0; i < propertyIterations; i += 1) randomText(random),
    ];

    for (int listening = 0; listening < 2; listening += 1) {
      final Future<List<String>> heardIdentifiers = notifications
          .openedIdentifiers
          .take(propertyIterations)
          .toList();
      for (final String identifier in openedIdentifiers) {
        await _callFromNativeSide(
          MethodCall(notificationOpenedMethod, identifier),
        );
      }

      expect(await heardIdentifiers, openedIdentifiers);
    }
  });

  test('test_is_app_in_foreground_property_is_what_was_last_told', () async {
    final Random random = seededRandom(88303);
    final ChannelSystemNotifications notifications =
        ChannelSystemNotifications(channel: _channel);
    expect(notifications.isAppInForeground.value, isTrue);

    for (int i = 0; i < propertyIterations; i += 1) {
      final bool isInForeground = random.nextBool();

      await _callFromNativeSide(
        MethodCall(foregroundChangedMethod, isInForeground),
      );

      expect(notifications.isAppInForeground.value, isInForeground);
    }
  });

  test(
    'test_channel_handler_property_an_unknown_call_has_no_answer',
    () async {
      final Random random = seededRandom(88304);
      final ChannelSystemNotifications notifications =
          ChannelSystemNotifications(channel: _channel);

      for (int i = 0; i < propertyIterations; i += 1) {
        final ByteData? answer = await _callFromNativeSide(
          MethodCall('unknown ${randomText(random)}', randomText(random)),
        );

        expect(answer, isNull);
        expect(notifications.isAppInForeground.value, isTrue);
      }
    },
  );
}
