import 'package:agent_orchestration/app.dart';
import 'package:agent_orchestration/features/main_window/menu/api.dart';
import 'package:agent_orchestration/features/main_window/startup/api.dart';
import 'package:agent_orchestration/features/main_window/windows/agon_popup_app.dart';
import 'package:agent_orchestration/features/main_window/windows/app_window_page.dart';
import 'package:agent_orchestration/features/main_window/windows/open_app_window.dart';
import 'package:agent_orchestration/features/main_window/windows/run_window_app.dart';
import 'package:agent_orchestration/features/main_window/windows/run_window_opener.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';

class AppWindowContent extends StatefulWidget {
  const AppWindowContent({
    required this.window,
    required this.startup,
    required this.problemMessenger,
    required this.runWindowOpener,
    required this.onFullAppChosen,
    super.key,
  });

  final OpenAppWindow window;
  final NodeStartup startup;
  final ProblemMessenger problemMessenger;
  final RunWindowOpener runWindowOpener;
  final VoidCallback onFullAppChosen;

  @override
  State<AppWindowContent> createState() => _AppWindowContentState();
}

class _AppWindowContentState extends State<AppWindowContent> {
  late final MessengerKey _messengerKey = widget.problemMessenger
      .addMessengerKey();

  @override
  void dispose() {
    widget.problemMessenger.removeMessengerKey(_messengerKey);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return NodeStartupGate(
      startup: widget.startup,
      buildStartedApp: _buildStartedApp,
    );
  }

  Widget _buildStartedApp(StartedApp started) {
    final AppWindowPage page = widget.window.page;

    switch (page) {
      case StartingWindowPage():
        return AgentOrchestrationApp(
          dependencies: started.dependencies,
          navigation: started.navigation,
          messengerKey: _messengerKey,
          runWindowOpener: widget.runWindowOpener,
          agonSession: started.agonSession,
        );
      case SectionWindowPage(:final AppNavigation navigation):
        return AgentOrchestrationApp(
          dependencies: started.dependencies,
          navigation: navigation,
          messengerKey: _messengerKey,
          runWindowOpener: widget.runWindowOpener,
          agonSession: started.agonSession,
        );
      case AgonPopupPage(:final AppNavigation navigation):
        return AgonPopupApp(
          started: started,
          navigation: navigation,
          onFullAppChosen: widget.onFullAppChosen,
          onClosed: widget.window.nativeWindow.close,
          messengerKey: _messengerKey,
        );
      case RunWindowPage(:final AppNavigation navigation):
        return RunWindowApp(
          navigation: navigation,
          dependencies: started.dependencies,
          onTopSwitch: widget.window.nativeWindow,
          onAgonChosen: () => _openAgonWindow(navigation),
          messengerKey: _messengerKey,
        );
    }
  }

  void _openAgonWindow(AppNavigation navigation) {
    final TaskRunRoute runRoute = navigation.routes.first as TaskRunRoute;
    widget.runWindowOpener.openAgonWindow(runRoute.runId);
  }
}
