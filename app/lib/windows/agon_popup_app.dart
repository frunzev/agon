import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/screens/desktop/agon_popup_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/problem_messenger.dart';
import 'package:agent_orchestration/startup/node_app_start.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/themed_app.dart';

class AgonPopupApp extends StatelessWidget {
  const AgonPopupApp({
    required this.started,
    required this.navigation,
    required this.onFullAppChosen,
    required this.onClosed,
    required this.messengerKey,
    super.key,
  });

  final StartedApp started;
  final AppNavigation navigation;
  final VoidCallback onFullAppChosen;
  final VoidCallback onClosed;
  final MessengerKey messengerKey;

  @override
  Widget build(BuildContext context) {
    final AppDependencies dependencies = started.dependencies;
    return ThemedApp(
      messengerKey: messengerKey,
      appearanceSetting: dependencies.appearanceSetting,
      home: Scaffold(
        body: Padding(
          padding: const EdgeInsets.all(AppSpacing.space3),
          child: AgonPopupScreen(
            dependencies: dependencies,
            control: dependencies.desktopGate!.control,
            session: started.agonSession,
            popupNavigation: navigation,
            appNavigation: started.navigation,
            onFullAppChosen: onFullAppChosen,
            onClosed: onClosed,
          ),
        ),
      ),
    );
  }
}
