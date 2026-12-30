import 'package:agent_orchestration/shared/background/login_item.dart';
import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/background/tray_presence.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';

import 'memory_start_at_login_choice_store.dart';

const String refusedLoginItemMessage = 'The login item was refused';
const String refusedTrayMessage = 'the tray was refused';
const String registerCall = 'register';
const String unregisterCall = 'unregister';
const String stayInTrayCall = 'stayInTray';
const String leaveTrayCall = 'leaveTray';

final class RecordingLoginItem implements LoginItem {
  bool isRegistered = false;
  final List<String> calls = <String>[];

  @override
  Future<void> register() async {
    calls.add(registerCall);
    isRegistered = true;
  }

  @override
  Future<void> unregister() async {
    calls.add(unregisterCall);
    isRegistered = false;
  }
}

final class RecordingTrayPresence implements TrayPresence {
  bool isInTray = false;
  final List<String> calls = <String>[];

  @override
  Future<void> stayInTray() async {
    calls.add(stayInTrayCall);
    isInTray = true;
  }

  @override
  Future<void> leaveTray() async {
    calls.add(leaveTrayCall);
    isInTray = false;
  }
}

final class RefusingLoginItem implements LoginItem {
  @override
  Future<void> register() async {
    throw PeopleFacingRefusal(refusedLoginItemMessage);
  }

  @override
  Future<void> unregister() async {
    throw PeopleFacingRefusal(refusedLoginItemMessage);
  }
}

final class RefusingTrayPresence implements TrayPresence {
  @override
  Future<void> stayInTray() async {
    throw PeopleFacingRefusal(refusedTrayMessage);
  }

  @override
  Future<void> leaveTray() async {
    throw PeopleFacingRefusal(refusedTrayMessage);
  }
}

final class RecordedRunnerPresence {
  RecordedRunnerPresence({required bool isStartAtLoginChosen})
    : loginItem = RecordingLoginItem(),
      trayPresence = RecordingTrayPresence(),
      choiceStore = MemoryStartAtLoginChoiceStore(
        isStartAtLoginChosen: isStartAtLoginChosen,
      );

  final RecordingLoginItem loginItem;
  final RecordingTrayPresence trayPresence;
  final MemoryStartAtLoginChoiceStore choiceStore;

  RunnerPresence get presence {
    return RunnerPresence(
      loginItem: loginItem,
      trayPresence: trayPresence,
      startAtLoginChoiceStore: choiceStore,
    );
  }

  bool get isKeptInBackground {
    return loginItem.isRegistered && trayPresence.isInTray;
  }

  bool get isUntouched {
    return loginItem.calls.isEmpty && trayPresence.calls.isEmpty;
  }
}
