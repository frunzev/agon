import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';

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
