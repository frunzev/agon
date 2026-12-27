import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/desktop/desktop_control.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

const String privateLabel = 'Private';

class PrivateButton extends StatelessWidget {
  const PrivateButton({required this.control, super.key});

  final DesktopControl control;

  @override
  Widget build(BuildContext context) {
    if (control.isPrivate) {
      return AppButton.pressed(
        label: privateLabel,
        icon: AppIconKind.lock,
        onPressed: control.turnPrivateOff,
      );
    }
    return AppButton.secondary(
      label: privateLabel,
      icon: AppIconKind.lock,
      onPressed: control.turnPrivateOn,
    );
  }
}
