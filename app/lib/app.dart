import 'package:flutter/material.dart';

import 'package:agent_orchestration/agon/agon_session.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_shell.dart';
import 'package:agent_orchestration/theme/themed_app.dart';
import 'package:agent_orchestration/windows/run_window_opener.dart';

class AgentOrchestrationApp extends StatelessWidget {
  const AgentOrchestrationApp({
    required this.dependencies,
    required this.navigation,
    required this.messengerKey,
    required this.runWindowOpener,
    this.agonSession,
    super.key,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final GlobalKey<ScaffoldMessengerState> messengerKey;
  final RunWindowOpener? runWindowOpener;
  final AgonSession? agonSession;

  @override
  Widget build(BuildContext context) {
    return ThemedApp(
      messengerKey: messengerKey,
      appearanceSetting: dependencies.appearanceSetting,
      home: AppShell(
        dependencies: dependencies,
        navigation: navigation,
        runWindowOpener: runWindowOpener,
        agonSession: agonSession,
      ),
    );
  }
}
