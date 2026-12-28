import 'package:flutter/foundation.dart';

final class SettingSaves<Settings extends Object> {
  SettingSaves({required this.onChanged});

  final VoidCallback onChanged;
  Settings? _lastChosen;
  late Future<void> _saving;

  bool get isSaving => _lastChosen != null;

  Settings findLatest(Settings stored) => _lastChosen ?? stored;

  Future<void> save(
    Settings chosen,
    Future<void> Function(Settings chosen) send,
  ) async {
    final bool isAlreadySaving = isSaving;
    _lastChosen = chosen;
    onChanged();
    if (isAlreadySaving) {
      return;
    }

    _saving = _sendUntilNewestIsSaved(
      chosen,
      send,
    ).whenComplete(_forgetLastChosen);
    await _saving;
  }

  Future<void> waitUntilSaved() async {
    if (isSaving) {
      await _saving;
    }
  }

  Future<void> _sendUntilNewestIsSaved(
    Settings chosen,
    Future<void> Function(Settings chosen) send,
  ) async {
    await send(chosen);

    final Settings newest = findLatest(chosen);
    if (!identical(newest, chosen)) {
      await _sendUntilNewestIsSaved(newest, send);
    }
  }

  void _forgetLastChosen() {
    _lastChosen = null;
    onChanged();
  }
}
