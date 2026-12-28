import 'package:flutter/material.dart';

import 'package:agent_orchestration/startup/startup_pages.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

const String otherDeviceDataTitle = 'This data belongs to another device';
const String pairThisDeviceLabel = 'Pair this device';
const String otherDeviceDataMessage =
    'It was probably copied or restored here: no key on this device opens it. '
    'If you moved nothing, unlock your password store, if you use one, and '
    'press Try again first. Pair this device from one that still opens your '
    'workspaces. Nothing is deleted: the old data moves into its own folder. '
    'If the app server ran in this data, its tasks and chats open only on '
    'the other device, so keep that device.';

class OtherDeviceDataPage extends StatelessWidget {
  const OtherDeviceDataPage({
    required this.onPair,
    required this.onRetry,
    super.key,
  });

  final VoidCallback onPair;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    return StartupChoicePage(
      title: otherDeviceDataTitle,
      message: otherDeviceDataMessage,
      choices: <Widget>[
        AppButton.primary(label: pairThisDeviceLabel, onPressed: onPair),
        AppButton.secondary(label: retryStartupLabel, onPressed: onRetry),
      ],
    );
  }
}
