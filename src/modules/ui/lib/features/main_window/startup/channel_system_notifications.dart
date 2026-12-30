import 'dart:async';

import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';

const String systemNotificationsChannelName =
    'agent_orchestration/system_notifications';
const String showNotificationMethod = 'show';
const String withdrawNotificationMethod = 'withdraw';
const String notificationOpenedMethod = 'opened';
const String foregroundChangedMethod = 'foregroundChanged';
const String notificationIdentifierArgument = 'identifier';
const String notificationTextArgument = 'text';

final class ChannelSystemNotifications implements SystemNotifications {
  ChannelSystemNotifications({required MethodChannel channel})
    : _channel = channel {
    _channel.setMethodCallHandler(_answer);
  }

  final MethodChannel _channel;
  final ValueNotifier<bool> _isAppInForeground = ValueNotifier<bool>(true);
  final StreamController<String> _openedIdentifiers =
      StreamController<String>.broadcast();

  @override
  ValueListenable<bool> get isAppInForeground => _isAppInForeground;

  @override
  Stream<String> get openedIdentifiers => _openedIdentifiers.stream;

  @override
  Future<void> show({required String identifier, required String text}) {
    return _channel.invokeMethod<void>(
      showNotificationMethod,
      <String, Object>{
        notificationIdentifierArgument: identifier,
        notificationTextArgument: text,
      },
    );
  }

  @override
  Future<void> withdraw(String identifier) {
    return _channel.invokeMethod<void>(
      withdrawNotificationMethod,
      <String, Object>{notificationIdentifierArgument: identifier},
    );
  }

  Future<void> _answer(MethodCall call) async {
    switch (call.method) {
      case notificationOpenedMethod:
        _openedIdentifiers.add(call.arguments as String);
      case foregroundChangedMethod:
        _isAppInForeground.value = call.arguments as bool;
      default:
        throw MissingPluginException('No system notice ${call.method}');
    }
  }
}
