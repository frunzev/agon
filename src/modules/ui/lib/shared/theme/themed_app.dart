import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/theme/app_theme.dart';
import 'package:agent_orchestration/shared/theme/apply_layout_density.dart';
import 'package:flutter/material.dart';

class ThemedApp extends StatelessWidget {
  const ThemedApp({
    required this.home,
    this.appearanceSetting,
    this.messengerKey,
    super.key,
  });

  final Widget home;
  final AppearanceSetting? appearanceSetting;
  final GlobalKey<ScaffoldMessengerState>? messengerKey;

  @override
  Widget build(BuildContext context) {
    final AppearanceSetting? setting = appearanceSetting;
    if (setting == null) {
      return _buildApp(defaultAppearance);
    }
    return ListenableBuilder(
      listenable: setting,
      builder: (BuildContext _, Widget? _) => _buildApp(setting.appearance),
    );
  }

  Widget _buildApp(Appearance appearance) {
    return MaterialApp(
      title: productName,
      scaffoldMessengerKey: messengerKey,
      debugShowCheckedModeBanner: false,
      theme: buildLightAppTheme(),
      darkTheme: buildDarkAppTheme(),
      themeMode: switch (appearance) {
        Appearance.dark => ThemeMode.dark,
        Appearance.light => ThemeMode.light,
        Appearance.sameAsDevice => ThemeMode.system,
      },
      themeAnimationStyle: AnimationStyle.noAnimation,
      builder: applyLayoutDensity,
      home: home,
    );
  }
}
