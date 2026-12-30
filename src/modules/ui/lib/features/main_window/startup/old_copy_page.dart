import 'package:agent_orchestration/features/devices/api.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/features/main_window/startup/set_up_again_button.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_pages.dart';
import 'package:agent_orchestration/features/main_window/startup/use_old_copy_dialog.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/shared/presentation/runner_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/material.dart';

class OldCopyPage extends StatelessWidget {
  const OldCopyPage({
    required this.copy,
    required this.onRetry,
    required this.onUseCopy,
    required this.onPairAgain,
    required this.networkReachRepository,
    super.key,
  });

  final OldCopy copy;
  final VoidCallback onRetry;
  final VoidCallback onUseCopy;
  final VoidCallback onPairAgain;
  final NetworkReachRepository networkReachRepository;

  @override
  Widget build(BuildContext context) {
    final String age = describeTimeSince(copy.savedAt, copy.seenAt);

    return StartupChoicePage(
      title: silentServerTitle,
      message:
          'This computer keeps a copy of it. Last change in the copy: $age. '
          'Newer work is not in it. $serverNetworkHint $revokedDeviceHint',
      choices: <Widget>[
        AppButton.primary(label: retryStartupLabel, onPressed: onRetry),
        _UseOldCopyButton(onConfirmed: onUseCopy),
        SetUpAgainButton(
          label: enterPairingCodeLabel,
          onConfirmed: onPairAgain,
        ),
      ],
      setting: NetworkReachSwitch(
        networkReachRepository: networkReachRepository,
      ),
    );
  }
}

class _UseOldCopyButton extends StatelessWidget {
  const _UseOldCopyButton({required this.onConfirmed});

  final VoidCallback onConfirmed;

  @override
  Widget build(BuildContext context) {
    return AppButton.secondary(
      label: useOldCopyLabel,
      onPressed: () => _askBeforeUsing(context),
    );
  }

  Future<void> _askBeforeUsing(BuildContext context) async {
    final OldCopyChoice? choice = await showAppDialog<OldCopyChoice>(
      context: context,
      builder: (BuildContext _) => const UseOldCopyDialog(),
    );
    if (choice == OldCopyChoice.useCopy) {
      onConfirmed();
    }
  }
}
