import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/main_window/menu/api.dart';
import 'package:agent_orchestration/features/main_window/startup/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/themed_app.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';

const double _titleStripHeight = AppSpacing.space6;

EdgeInsets _choosePadding() {
  const EdgeInsets padding = EdgeInsets.all(AppSpacing.space3);
  if (defaultTargetPlatform == TargetPlatform.macOS) {
    return padding.copyWith(top: _titleStripHeight);
  }
  return padding;
}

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
          padding: _choosePadding(),
          child: AgonPopupScreen(
            dependencies: dependencies,
            control: dependencies.desktopGate!.control,
            session: started.agonSession,
            files: started.popupFiles,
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
