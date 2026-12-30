import 'dart:async';
import 'dart:io';

import 'package:agent_orchestration/features/main_window/flutter_windowing/flutter_windowing_switch.dart';
import 'package:agent_orchestration/features/main_window/menu/problem_messenger.dart';
import 'package:agent_orchestration/features/main_window/startup/native_library_source.dart';
import 'package:agent_orchestration/features/main_window/startup/node_startup.dart';
import 'package:agent_orchestration/features/main_window/windows/run_several_windows.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:flutter/material.dart';

import '../shared/desktop/support/recording_desktop_surface.dart';
import '../support/fakes.dart';
import 'support/hosting_device.dart';

export 'support/native_app.dart';

const String _folderVariable = 'LIVE_CHECK_FOLDER';
const int _appServerPort = 18731;

void main() {
  final String? folderPath = Platform.environment[_folderVariable];
  if (folderPath == null) {
    throw StateError('Name the folder of the live check in $_folderVariable');
  }

  turnOnFlutterWindowing();
  WidgetsFlutterBinding.ensureInitialized();
  final ProblemMessenger problemMessenger = ProblemMessenger();
  WidgetsBinding.instance.platformDispatcher.onError =
      problemMessenger.showProblem;

  final HostingDevice device = HostingDevice(
    workingDirectory: Directory(folderPath),
    appServerPort: _appServerPort,
    runner: const DetectedRunnerSettings(),
    librarySource: chooseBundledLibrarySource(Platform.operatingSystem),
  );
  final NodeStartup startup = NodeStartup(
    startApp: device.startApp,
    startAppAsNewDevice: device.startAppAsNewDevice,
    startAppOnOldCopy: device.startAppOnOldCopy,
    startAppSettingDataAside: device.startAppSettingDataAside,
    startAppOnRunningNode: device.startAppOnRunningNode,
    findOldCopy: device.findOldCopy,
    openNetworkReach: device.openNetworkReach,
  );
  AppLifecycleListener(onExitRequested: startup.stopBeforeExit);
  unawaited(startup.loadAppearanceSetting(FakeAppearanceStore()));
  startup.start();
  runSeveralWindows(
    startup: startup,
    problemMessenger: problemMessenger,
    desktopSurface: RecordingDesktopSurface(),
  );
}
