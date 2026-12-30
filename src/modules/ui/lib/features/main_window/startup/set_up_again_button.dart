import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/material.dart';

const String setUpDeviceAgainLabel = 'Set up this device again';
const String enterPairingCodeLabel = 'Enter a pairing code';
const String keepDeviceDataLabel = 'Keep data';
const String deleteDeviceDataLabel = 'Delete and set up';

enum SetUpAgainChoice { keepData, deleteData }

class SetUpAgainButton extends StatelessWidget {
  const SetUpAgainButton({
    required this.onConfirmed,
    this.label = setUpDeviceAgainLabel,
    super.key,
  });

  final VoidCallback onConfirmed;
  final String label;

  @override
  Widget build(BuildContext context) {
    return AppButton.secondary(
      label: label,
      onPressed: () => askBeforeDeletingDeviceData(
        context: context,
        onConfirmed: onConfirmed,
      ),
    );
  }
}

Future<void> askBeforeDeletingDeviceData({
  required BuildContext context,
  required VoidCallback onConfirmed,
}) async {
  final SetUpAgainChoice? choice = await showAppDialog<SetUpAgainChoice>(
    context: context,
    builder: (BuildContext _) => const SetUpAgainDialog(),
  );
  if (choice == SetUpAgainChoice.deleteData) {
    onConfirmed();
  }
}

class SetUpAgainDialog extends StatelessWidget {
  const SetUpAgainDialog({super.key});

  @override
  Widget build(BuildContext context) {
    final NavigatorState navigator = Navigator.of(context);

    return AppDialog(
      title: "Delete this device's data?",
      content: const <Widget>[
        Text(
          'Setting it up again deletes its account and keys. If the app '
          'server runs here, all its workspaces, tasks and chats are deleted '
          'too. This cannot be undone.',
        ),
      ],
      actions: <Widget>[
        AppButton.secondary(
          label: keepDeviceDataLabel,
          onPressed: () => navigator.pop(SetUpAgainChoice.keepData),
        ),
        AppButton.danger(
          label: deleteDeviceDataLabel,
          onPressed: () => navigator.pop(SetUpAgainChoice.deleteData),
        ),
      ],
    );
  }
}
