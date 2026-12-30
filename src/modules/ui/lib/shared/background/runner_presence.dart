import 'package:agent_orchestration/shared/background/login_item.dart';
import 'package:agent_orchestration/shared/background/start_at_login_choice_store.dart';
import 'package:agent_orchestration/shared/background/tray_presence.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';

typedef _PresenceChange = Future<void> Function();

final class RunnerPresence {
  RunnerPresence({
    required this.loginItem,
    required this.trayPresence,
    required this.startAtLoginChoiceStore,
  });

  final LoginItem loginItem;
  final TrayPresence trayPresence;
  final StartAtLoginChoiceStore startAtLoginChoiceStore;
  Future<void> _previousChangeDone = Future<void>.value();

  Future<void> keepForRole(DeviceRole role) {
    return _runAfterPreviousChange(() => _keepForRole(role));
  }

  Future<void> startAtLogin() {
    return _runAfterPreviousChange(() async {
      await loginItem.register();
      await _saveChoiceKeepingLoginItemInLine(isChosen: true);
    });
  }

  Future<void> stopStartingAtLogin() {
    return _runAfterPreviousChange(() async {
      await loginItem.unregister();
      await _saveChoiceKeepingLoginItemInLine(isChosen: false);
    });
  }

  Future<void> _saveChoiceKeepingLoginItemInLine({
    required bool isChosen,
  }) async {
    try {
      await startAtLoginChoiceStore.saveIsStartAtLoginChosen(
        isChosen: isChosen,
      );
    } on Object {
      final bool isStartAtLoginSaved = await startAtLoginChoiceStore
          .readIsStartAtLoginChosen();
      if (isStartAtLoginSaved) {
        await loginItem.register();
      } else {
        await loginItem.unregister();
      }
      rethrow;
    }
  }

  Future<void> remove() {
    return _runAfterPreviousChange(() async {
      await trayPresence.leaveTray();
      await loginItem.unregister();
    });
  }

  Future<void> _keepForRole(DeviceRole role) async {
    if (!roleRunsTasks(role)) {
      return;
    }

    await trayPresence.stayInTray();

    final bool isStartAtLoginChosen = await startAtLoginChoiceStore
        .readIsStartAtLoginChosen();
    if (isStartAtLoginChosen) {
      await loginItem.register();
    }
  }

  Future<void> _runAfterPreviousChange(_PresenceChange change) {
    final Future<void> changeDone = _previousChangeDone.then(
      (void _) => change(),
    );
    _previousChangeDone = changeDone.then((void _) {}, onError: (Object _) {});
    return changeDone;
  }
}
