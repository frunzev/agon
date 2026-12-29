import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/appearance_store.dart';
import 'package:agent_orchestration/desktop/desktop_surface.dart';
import 'package:agent_orchestration/desktop/platform_computer.dart';
import 'package:agent_orchestration/shell/problem_messenger.dart';
import 'package:agent_orchestration/startup/local_node_start.dart';
import 'package:agent_orchestration/startup/node_app_start.dart';
import 'package:agent_orchestration/startup/node_startup.dart';
import 'package:agent_orchestration/startup/single_window_app.dart';
import 'package:agent_orchestration/storage.dart';
import 'package:agent_orchestration/windows/flutter_windowing/flutter_windowing_switch.dart';
import 'package:agent_orchestration/windows/run_main_view_with_popup.dart';
import 'package:agent_orchestration/windows/run_several_windows.dart';
import 'package:agent_orchestration/windows/several_windows_support.dart';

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
