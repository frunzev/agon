import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

const String draftWithAgentLabel = 'Draft with an agent';

class DraftWithAgentButton extends StatelessWidget {
  const DraftWithAgentButton({required this.onPressed, super.key});

  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    return AppButton.secondary(
      label: draftWithAgentLabel,
      icon: AppIconKind.draft,
      onPressed: onPressed,
    );
  }
}
