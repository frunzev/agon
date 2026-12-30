import 'package:agent_orchestration/features/devices/pair_device/api.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_list_field.dart';
import 'package:flutter/widgets.dart';

const String changeDeviceRoleLabel = 'Change role';
const String _deviceKind = 'computer';

class ChangeDeviceRoleDialog extends StatefulWidget {
  const ChangeDeviceRoleDialog({required this.device, super.key});

  final Device device;

  @override
  State<ChangeDeviceRoleDialog> createState() =>
      _ChangeDeviceRoleDialogState();
}

class _ChangeDeviceRoleDialogState extends State<ChangeDeviceRoleDialog> {
  late DeviceRole _role = widget.device.role;

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);
    final bool isChanged = _role != widget.device.role;

    return AppDialog(
      title: 'How is ${widget.device.name} used?',
      content: <Widget>[
        ChoiceListField<DeviceRole>(
          options: <ChoiceOption<DeviceRole>>[
            for (final DeviceRole role in DeviceRole.values)
              describeSetupRoleChoice(role: role, deviceKind: _deviceKind),
          ],
          selected: _role,
          onChanged: (DeviceRole role) => setState(() => _role = role),
        ),
      ],
      actions: <Widget>[
        AppButton.secondary(label: 'Cancel', onPressed: navigator.pop),
        AppButton.primary(
          label: changeDeviceRoleLabel,
          onPressed: isChanged ? () => navigator.pop(_role) : null,
        ),
      ],
    );
  }
}
