import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';

const String askAgonLabel = 'Ask Agon';

class AskAgonButton extends StatelessWidget {
  const AskAgonButton({required this.navigation, super.key});

  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return AppButton.primary(
      label: askAgonLabel,
      icon: AppIconKind.send,
      onPressed: navigation.askAgon,
    );
  }
}
