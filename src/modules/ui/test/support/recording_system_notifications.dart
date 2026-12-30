import 'dart:async';

import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:flutter/foundation.dart';

final class RecordingSystemNotifications implements SystemNotifications {
  final ValueNotifier<bool> _isAppInForeground = ValueNotifier<bool>(true);
  final StreamController<String> _openedIdentifiers =
      StreamController<String>.broadcast(sync: true);
  final Map<String, String> _textsByIdentifier = <String, String>{};
  bool _isPermissionRefused = false;
  int permissionRequestCount = 0;

  List<String> get shownTexts => List<String>.of(_textsByIdentifier.values);

  @override
  ValueListenable<bool> get isAppInForeground => _isAppInForeground;

  @override
  Stream<String> get openedIdentifiers => _openedIdentifiers.stream;

  void leaveApp() {
    _isAppInForeground.value = false;
  }

  void openApp() {
    _isAppInForeground.value = true;
  }

  void refusePermission() {
    _isPermissionRefused = true;
  }

  void openNotification(String text) {
    final String identifier = _textsByIdentifier.keys.singleWhere(
      (String shown) => _textsByIdentifier[shown] == text,
    );
    _textsByIdentifier.remove(identifier);
    openApp();
    _openedIdentifiers.add(identifier);
  }

  @override
  Future<void> show({required String identifier, required String text}) async {
    permissionRequestCount += 1;
    if (!_isPermissionRefused) {
      _textsByIdentifier[identifier] = text;
    }
  }

  @override
  Future<void> withdraw(String identifier) async {
    _textsByIdentifier.remove(identifier);
  }

  Future<void> close() => _openedIdentifiers.close();
}
