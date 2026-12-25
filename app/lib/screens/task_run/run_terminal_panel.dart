import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/runner_terminal.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/task_run/chat_beside_panel.dart';
import 'package:agent_orchestration/screens/terminals/terminal_offer.dart';
import 'package:agent_orchestration/screens/terminals/terminal_panel.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';

const String moveTerminalLeftLabel = 'Move to the left';
const String moveTerminalRightLabel = 'Move to the right';

TerminalPlace? findStepTerminalPlace({
  required Run run,
  required RunStep step,
  required AppDependencies dependencies,
}) {
  final DeviceId? runnerId = step.runner;
  final List<Runner> runners = dependencies.runnerRepository.listRunners();
  for (final Runner runner in runners) {
    final bool isOffered =
        runner.deviceId == runnerId &&
        offersTerminal(
          runner: runner,
          thisDevice: dependencies.deviceRepository.currentDevice(),
          serverState: dependencies.workspaceRepository
              .findAppServerStatus()
              .state,
        );
    if (isOffered) {
      return TerminalPlace.taskFolder(
        runnerId: runner.deviceId,
        runId: run.id,
      );
    }
  }
  return null;
}

class RunTerminalPanel extends StatelessWidget {
  const RunTerminalPanel({
    required this.place,
    required this.side,
    required this.dependencies,
    required this.onMoved,
    required this.onClosed,
    super.key,
  });

  final TerminalPlace place;
  final PanelSide side;
  final AppDependencies dependencies;
  final VoidCallback onMoved;
  final VoidCallback onClosed;

  @override
  Widget build(BuildContext context) {
    return TerminalPanel(
      key: ValueKey<TerminalPlace>(place),
      repository: dependencies.terminalRepository,
      place: place,
      runnerName: dependencies.deviceRepository
          .findDevice(place.runnerId)
          .name,
      onClosed: onClosed,
      moveButton: LayoutSize.of(context).isLarge ? _buildMoveButton() : null,
    );
  }

  Widget _buildMoveButton() {
    return AppIconButton.quiet(
      label: side == PanelSide.left
          ? moveTerminalRightLabel
          : moveTerminalLeftLabel,
      icon: AppIconKind.panel,
      onPressed: onMoved,
    );
  }
}
