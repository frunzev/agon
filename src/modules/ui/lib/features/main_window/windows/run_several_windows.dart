import 'package:agent_orchestration/features/main_window/menu/api.dart';
import 'package:agent_orchestration/features/main_window/startup/api.dart';
import 'package:agent_orchestration/features/main_window/windows/agon_round_button.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/app_windows_host.dart';
import 'package:agent_orchestration/features/main_window/flutter_windowing/api.dart';
import 'package:agent_orchestration/features/main_window/windows/window_menu.dart';
import 'package:agent_orchestration/shared/desktop/desktop_surface.dart';
import 'package:flutter/widgets.dart';

void runSeveralWindows({
  required NodeStartup startup,
  required ProblemMessenger problemMessenger,
  required DesktopSurface desktopSurface,
}) {
  final FlutterNativeWindows nativeWindows = FlutterNativeWindows();
  final AppWindowList windowList = AppWindowList(nativeWindows: nativeWindows);
  listenToWindowMenu(windowList);
  windowList.openStartingWindow();
  AgonRoundButton(
    startup: startup,
    surface: desktopSurface,
    windowList: windowList,
  ).start();

  runWidget(
    AppWindowsHost(
      windowList: windowList,
      nativeWindows: nativeWindows,
      startup: startup,
      problemMessenger: problemMessenger,
      onFullAppChosen: windowList.showStartingWindow,
    ),
  );
}
