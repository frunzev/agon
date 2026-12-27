import 'dart:async';

import 'package:flutter/foundation.dart';

final class SettingSaves<Settings extends Object> {
  SettingSaves({required this.onChanged});

  final VoidCallback onChanged;
  Settings? _lastChosen;
  Future<void> _lastSaveEnd = Future<void>.value();

  Settings findLatest(Settings stored) => _lastChosen ?? stored;

  Future<void> save(
    Settings chosen,
    Future<void> Function(Settings chosen) send,
  ) async {
    final Future<void> earlierSaveEnd = _lastSaveEnd;
    final Completer<void> saveEnd = Completer<void>();
    _lastSaveEnd = saveEnd.future;
    _lastChosen = chosen;
    onChanged();

    await earlierSaveEnd;
    try {
      await send(chosen);
    } finally {
      saveEnd.complete();
      _forget(chosen);
    }
  }

  void _forget(Settings saved) {
    if (identical(_lastChosen, saved)) {
      _lastChosen = null;
      onChanged();
    }
  }
}
