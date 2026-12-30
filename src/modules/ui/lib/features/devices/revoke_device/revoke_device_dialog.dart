import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/material.dart';

enum RevokeChoice { keep, revoke }

class RevokeDeviceDialog extends StatelessWidget {
  const RevokeDeviceDialog({
    required this.device,
    required this.role,
    required this.workspaceNames,
    required this.lastSeen,
    required this.pairing,
    required this.workspaceLoss,
    super.key,
  });

  final Device device;
  final String role;
  final String workspaceNames;
  final String lastSeen;
  final String pairing;
  final String? workspaceLoss;

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);

    return AppDialog(
      title: 'Revoke ${device.name}?',
      content: <Widget>[
        const Text(
          'Its key stops working in every workspace at once. To come back, '
          'it has to be paired again.',
        ),
        if (workspaceLoss case final String loss) Text(loss),
        FactList(
          facts: <Fact>[
            Fact(term: 'Role', description: <TextSegment>[TextSegment(role)]),
            Fact(
              term: 'Used in',
              description: <TextSegment>[TextSegment(workspaceNames)],
            ),
            Fact(
              term: 'Last seen',
              description: <TextSegment>[TextSegment(lastSeen)],
            ),
            Fact(
              term: 'Paired',
              description: <TextSegment>[TextSegment(pairing)],
            ),
          ],
        ),
      ],
      actions: <Widget>[
        AppButton.secondary(
          label: 'Keep device',
          onPressed: () => navigator.pop(RevokeChoice.keep),
        ),
        AppButton.danger(
          label: 'Revoke device',
          onPressed: () => navigator.pop(RevokeChoice.revoke),
        ),
      ],
    );
  }
}
