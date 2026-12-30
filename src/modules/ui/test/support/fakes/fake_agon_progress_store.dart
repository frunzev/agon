import 'dart:async';

import 'package:agent_orchestration/shared/data/agon_progress_store.dart';
import 'package:agent_orchestration/shared/data/models/agon_progress.dart';

final class FakeAgonProgressStore implements AgonProgressStore {
  AgonProgress? _progress;
  int? _savesLeft;
  late Future<bool> _laterSave;

  void endAppAfterSaves(int saveCount) {
    _savesLeft = saveCount;
    _laterSave = Completer<bool>().future;
  }

  void refuseAfterSaves(int saveCount) {
    _savesLeft = saveCount;
    _laterSave = Future<bool>.value(false);
  }

  void startAppAgain() {
    _savesLeft = null;
  }

  @override
  Future<AgonProgress?> readProgress() async => _progress;

  @override
  Future<bool> saveProgress(AgonProgress progress) {
    final int? savesLeft = _savesLeft;
    if (savesLeft == 0) {
      return _laterSave;
    }

    if (savesLeft != null) {
      _savesLeft = savesLeft - 1;
    }
    _progress = progress;
    return Future<bool>.value(true);
  }
}
