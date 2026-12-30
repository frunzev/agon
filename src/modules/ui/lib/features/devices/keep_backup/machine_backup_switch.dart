import 'dart:async';

import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter/widgets.dart';

typedef ChangeMachineBackup = Future<void> Function();

class MachineBackupSwitch extends StatefulWidget {
  const MachineBackupSwitch({
    required this.deviceName,
    required this.isOn,
    required this.onTurnedOn,
    required this.onTurnedOff,
    super.key,
  });

  final String deviceName;
  final bool isOn;
  final ChangeMachineBackup onTurnedOn;
  final ChangeMachineBackup onTurnedOff;

  @override
  State<MachineBackupSwitch> createState() => _MachineBackupSwitchState();
}

class _MachineBackupSwitchState extends State<MachineBackupSwitch> {
  bool _isChanging = false;

  @override
  Widget build(BuildContext context) {
    return SwitchToggle(
      semanticLabel: _label,
      value: widget.isOn,
      onChanged: _isChanging ? null : (bool _) => unawaited(_change()),
    );
  }

  String get _label => 'Keep a backup on ${widget.deviceName}';

  Future<void> _change() async {
    final ChangeMachineBackup change = widget.isOn
        ? widget.onTurnedOff
        : widget.onTurnedOn;

    setState(() => _isChanging = true);
    try {
      await runShowingRefusal(
        context: context,
        title: _label,
        actionLabel: changeSettingLabel,
        action: change,
      );
    } finally {
      if (mounted) {
        setState(() => _isChanging = false);
      }
    }
  }
}
