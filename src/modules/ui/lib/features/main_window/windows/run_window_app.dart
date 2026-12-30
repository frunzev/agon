import 'package:agent_orchestration/features/main_window/menu/api.dart';
import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';
import 'package:agent_orchestration/features/main_window/windows/run_window_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/theme/themed_app.dart';
import 'package:flutter/material.dart';

class RunWindowApp extends StatelessWidget {
  const RunWindowApp({
    required this.navigation,
    required this.dependencies,
    required this.onTopSwitch,
    required this.onAgonChosen,
    required this.messengerKey,
    super.key,
  });

  final AppNavigation navigation;
  final AppDependencies dependencies;
  final OnTopSwitch onTopSwitch;
  final VoidCallback onAgonChosen;
  final MessengerKey messengerKey;

  @override
  Widget build(BuildContext context) {
    return ThemedApp(
      messengerKey: messengerKey,
      appearanceSetting: dependencies.appearanceSetting,
      home: Scaffold(
        body: SafeArea(
          child: RunWindowScreen(
            navigation: navigation,
            dependencies: dependencies,
            onTopSwitch: onTopSwitch,
            onAgonChosen: onAgonChosen,
          ),
        ),
      ),
    );
  }
}
