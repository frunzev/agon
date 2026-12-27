import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/desktop/desktop_surface.dart';
import 'package:agent_orchestration/shell/problem_messenger.dart';
import 'package:agent_orchestration/startup/node_startup.dart';
import 'package:agent_orchestration/startup/single_window_app.dart';
import 'package:agent_orchestration/windows/agon_round_button.dart';
import 'package:agent_orchestration/windows/app_window_list.dart';
import 'package:agent_orchestration/windows/app_windows_host.dart';
import 'package:agent_orchestration/windows/flutter_windowing/flutter_native_windows.dart';
import 'package:agent_orchestration/windows/window_channel.dart';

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
