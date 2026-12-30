import 'dart:async';

import 'package:agent_orchestration/features/main_window/menu/api.dart';
import 'package:agent_orchestration/features/main_window/startup/api.dart';
import 'package:agent_orchestration/features/main_window/windows/agon_round_button.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/app_windows_host.dart';
import 'package:agent_orchestration/features/main_window/flutter_windowing/api.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:agent_orchestration/shared/desktop/desktop_surface.dart';
import 'package:flutter/widgets.dart';

const String _showMainWindowMethod = 'showMainWindow';

void runMainViewWithPopup({
  required NodeStartup startup,
  required ProblemMessenger problemMessenger,
  required DesktopSurface desktopSurface,
}) {
  final FlutterNativeWindows nativeWindows = FlutterNativeWindows();
  final AppWindowList windowList = AppWindowList(nativeWindows: nativeWindows);
  AgonRoundButton(
    startup: startup,
    surface: desktopSurface,
    windowList: windowList,
  ).start();

  runWidget(
    ViewCollection(
      views: <Widget>[
        View(
          view: WidgetsBinding.instance.platformDispatcher.implicitView!,
          child: buildSingleWindowGate(
            startup: startup,
            messengerKey: problemMessenger.addMessengerKey(),
          ),
        ),
        AppWindowsHost(
          windowList: windowList,
          nativeWindows: nativeWindows,
          startup: startup,
          problemMessenger: problemMessenger,
          onFullAppChosen: _showMainWindow,
        ),
      ],
    ),
  );
}

void _showMainWindow() {
  unawaited(windowChannel.invokeMethod<void>(_showMainWindowMethod));
}
