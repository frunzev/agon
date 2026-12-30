import 'dart:async';

import 'package:agent_orchestration/features/main_window/api.dart';
import 'package:agent_orchestration/shared/data/appearance_store.dart';
import 'package:agent_orchestration/shared/desktop/desktop_surface.dart';
import 'package:agent_orchestration/shared/desktop/platform_computer.dart';
import 'package:agent_orchestration/shared/storage.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

void main() => runAgon(const SharedPreferencesAppearanceStore());

void runAgon(AppearanceStore appearanceStore) {
  final DesktopSurface? desktopSurface = findPlatformDesktopSurface(
    defaultTargetPlatform,
  );
  if (desktopSurface != null) {
    turnOnFlutterWindowing();
  }

  WidgetsFlutterBinding.ensureInitialized();
  final ProblemMessenger problemMessenger = ProblemMessenger();
  WidgetsBinding.instance.platformDispatcher.onError =
      problemMessenger.showProblem;

  final NodeStartup startup = NodeStartup(
    startApp: startNodeApp,
    startAppAsNewDevice: startNodeAppAsNewDevice,
    startAppOnOldCopy: startNodeAppOnOldCopy,
    startAppSettingDataAside: startNodeAppSettingDataAside,
    startAppOnRunningNode: startNodeAppOnRunningNode,
    findOldCopy: findNodeOldCopy,
    openNetworkReach: openNodeNetworkReach,
  );
  AppLifecycleListener(onExitRequested: startup.stopBeforeExit);
  WidgetsBinding.instance.deferFirstFrame();
  unawaited(
    startup
        .loadAppearanceSetting(appearanceStore)
        .whenComplete(WidgetsBinding.instance.allowFirstFrame),
  );
  startup.start();

  if (desktopSurface == null) {
    final MessengerKey messengerKey = problemMessenger.addMessengerKey();
    runApp(
      buildSingleWindowGate(startup: startup, messengerKey: messengerKey),
    );
    return;
  }

  if (supportsSeveralWindows(defaultTargetPlatform)) {
    runSeveralWindows(
      startup: startup,
      problemMessenger: problemMessenger,
      desktopSurface: desktopSurface,
    );
    return;
  }

  runMainViewWithPopup(
    startup: startup,
    problemMessenger: problemMessenger,
    desktopSurface: desktopSurface,
  );
}
