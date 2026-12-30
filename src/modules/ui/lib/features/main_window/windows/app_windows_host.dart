import 'package:agent_orchestration/features/main_window/menu/api.dart';
import 'package:agent_orchestration/features/main_window/startup/api.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_content.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_list.dart';
import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:flutter/widgets.dart';

class AppWindowsHost extends StatelessWidget {
  const AppWindowsHost({
    required this.windowList,
    required this.nativeWindows,
    required this.startup,
    required this.problemMessenger,
    required this.onFullAppChosen,
    super.key,
  });

  final AppWindowList windowList;
  final NativeWindows nativeWindows;
  final NodeStartup startup;
  final ProblemMessenger problemMessenger;
  final VoidCallback onFullAppChosen;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(listenable: windowList, builder: _buildWindows);
  }

  Widget _buildWindows(BuildContext context, Widget? _) {
    final List<Widget> windowViews = <Widget>[];

    for (final OpenAppWindow window in windowList.windows) {
      final Widget content = AppWindowContent(
        window: window,
        startup: startup,
        problemMessenger: problemMessenger,
        runWindowOpener: windowList,
        onFullAppChosen: onFullAppChosen,
      );
      windowViews.add(
        KeyedSubtree(
          key: ObjectKey(window),
          child: window.nativeWindow.showContent(content),
        ),
      );
    }

    return nativeWindows.arrangeWindows(windowViews);
  }
}
