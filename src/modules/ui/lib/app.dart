import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/main_window/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/theme/themed_app.dart';
import 'package:flutter/material.dart';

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
