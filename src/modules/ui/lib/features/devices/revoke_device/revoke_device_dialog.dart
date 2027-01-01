import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/presentation/joined_names.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/material.dart';

enum RevokeChoice { keep, revoke, revokeWithLetIn }

class RevokeDeviceDialog extends StatelessWidget {
  const RevokeDeviceDialog({
    required this.device,
    required this.role,
    required this.workspaceNames,
    required this.lastSeen,
    required this.pairing,
    required this.workspaceLoss,
    required this.letInLoss,
    required this.serverChange,
    required this.stoppedJobs,
    required this.letIn,
    required this.letInJobs,
    super.key,
  });

  final Device device;
  final String role;
  final String workspaceNames;
  final String lastSeen;
  final String pairing;
  final String? workspaceLoss;
  final String? letInLoss;
  final String? serverChange;
  final List<String> stoppedJobs;
  final List<String> letIn;
  final List<String> letInJobs;

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);

    return AppDialog(
      title: 'Revoke ${device.name}?',
      content: <Widget>[
        const Text(
          'Its key stops working in every workspace at once, and the work it '
          'started stops. To come back, it has to be paired again.',
        ),
        if (workspaceLoss case final String loss) Text(loss),
        if (letInLoss case final String loss) Text(loss),
        if (serverChange case final String change) Text(change),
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
            if (stoppedJobs.isNotEmpty)
              Fact(
                term: 'Jobs that stop',
                description: <TextSegment>[
                  TextSegment(joinNames(stoppedJobs)),
                ],
              ),
            if (letIn.isNotEmpty)
              Fact(
                term: 'It also let in',
                description: <TextSegment>[TextSegment(joinNames(letIn))],
              ),
            if (letInJobs.isNotEmpty)
              Fact(
                term: 'Jobs of those it let in',
                description: <TextSegment>[TextSegment(joinNames(letInJobs))],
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
        if (letIn.isNotEmpty)
          AppButton.danger(
            label: 'Revoke it and all it let in',
            onPressed: () => navigator.pop(RevokeChoice.revokeWithLetIn),
          ),
      ],
    );
  }
}
