import 'package:flutter/foundation.dart';

abstract interface class SystemNotifications {
  ValueListenable<bool> get isAppInForeground;

  Stream<String> get openedIdentifiers;

  Future<void> show({required String identifier, required String text});

  Future<void> withdraw(String identifier);
}
