import 'package:flutter/material.dart';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';

const String openFilesLabel = 'Open files';

class OpenFilesButton extends StatelessWidget {
  const OpenFilesButton({
    required this.filesRoute,
    required this.navigation,
    super.key,
  });

  final ProjectFilesRoute filesRoute;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return AppIconButton.secondary(
      label: openFilesLabel,
      icon: AppIconKind.project,
      onPressed: () => navigation.openRoute(filesRoute),
    );
  }
}
