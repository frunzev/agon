import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/widgets.dart';

const String keepOnTopLabel = 'Keep on top';
const String stopKeepingOnTopLabel = 'Stop keeping on top';

class KeepOnTopButton extends StatefulWidget {
  const KeepOnTopButton({required this.onTopSwitch, super.key});

  final OnTopSwitch onTopSwitch;

  @override
  State<KeepOnTopButton> createState() => _KeepOnTopButtonState();
}

class _KeepOnTopButtonState extends State<KeepOnTopButton> {
  bool _isKeptOnTop = false;

  @override
  Widget build(BuildContext context) {
    if (_isKeptOnTop) {
      return AppIconButton.pressed(
        label: stopKeepingOnTopLabel,
        icon: AppIconKind.pin,
        onPressed: _stopKeepingOnTop,
      );
    }
    return AppIconButton.secondary(
      label: keepOnTopLabel,
      icon: AppIconKind.pin,
      onPressed: _keepOnTop,
    );
  }

  void _keepOnTop() {
    widget.onTopSwitch.keepOnTop();
    setState(() {
      _isKeptOnTop = true;
    });
  }

  void _stopKeepingOnTop() {
    widget.onTopSwitch.stopKeepingOnTop();
    setState(() {
      _isKeptOnTop = false;
    });
  }
}
