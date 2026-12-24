import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

const String _askAgonLabel = 'Ask Agon';

class AskAgonButton extends StatelessWidget {
  const AskAgonButton({required this.navigation, super.key});

  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return AppButton.primary(
      label: _askAgonLabel,
      icon: AppIconKind.send,
      onPressed: navigation.askAgon,
    );
  }
}
