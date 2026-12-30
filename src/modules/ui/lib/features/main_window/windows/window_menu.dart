import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:flutter/services.dart';

const String openNewWindowMethod = 'openNewWindow';
const String reopenMethod = 'reopen';
const String showStartingWindowMethod = 'showStartingWindow';

void answerWindowMenu(MethodCall call, {required AppWindowList windowList}) {
  switch (call.method) {
    case openNewWindowMethod:
      windowList.openSectionWindow();
    case reopenMethod:
      windowList.reopen();
    case showStartingWindowMethod:
      windowList.showStartingWindow();
    default:
      throw MissingPluginException('No window menu item ${call.method}');
  }
}

void listenToWindowMenu(AppWindowList windowList) {
  windowChannel.setMethodCallHandler(
    (MethodCall call) async => answerWindowMenu(call, windowList: windowList),
  );
}
