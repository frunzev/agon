import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/terminals/choose_terminal_runner_dialog.dart';
import 'package:agent_orchestration/screens/terminals/terminal_offer.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_dialog.dart';

class NewTerminalButton extends StatelessWidget {
  const NewTerminalButton({
    required this.runners,
    required this.navigation,
    super.key,
  });

  final List<Device> runners;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return AppButton.secondary(
      label: newTerminalLabel,
      icon: AppIconKind.terminal,
      onPressed: () => unawaited(_openTerminal(context)),
    );
  }

  Future<void> _openTerminal(BuildContext context) async {
    final DeviceId? chosenRunnerId = runners.length == 1
        ? runners.single.id
        : await showAppDialog<DeviceId>(
            context: context,
            builder: (BuildContext _) =>
                ChooseTerminalRunnerDialog(runners: runners),
          );
    if (chosenRunnerId != null) {
      navigation.openRoute(RunnerTerminalRoute(chosenRunnerId));
    }
  }
}
