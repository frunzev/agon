import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/material.dart';

const String pairAgainTitle = 'Pair this device again';
const String enterPairingCodeLabel = 'Enter a pairing code';
const String _pairAgainMessage =
    'This device cannot prove who let it in. Get a pairing code from a '
    'device that still works, then enter it here.';

class PairAgainPage extends StatelessWidget {
  const PairAgainPage({
    required this.onPairAgain,
    required this.onRetry,
    super.key,
  });

  final VoidCallback onPairAgain;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    return StartupChoicePage(
      title: pairAgainTitle,
      message: _pairAgainMessage,
      choices: <Widget>[
        _EnterPairingCodeButton(onConfirmed: onPairAgain),
        AppButton.secondary(label: retryStartupLabel, onPressed: onRetry),
      ],
    );
  }
}

class _EnterPairingCodeButton extends StatelessWidget {
  const _EnterPairingCodeButton({required this.onConfirmed});

  final VoidCallback onConfirmed;

  @override
  Widget build(BuildContext context) {
    return AppButton.primary(
      label: enterPairingCodeLabel,
      onPressed: () => askBeforeDeletingDeviceData(
        context: context,
        onConfirmed: onConfirmed,
      ),
    );
  }
}
