import 'package:agent_orchestration/features/tasks/run_task/chat_beside_panel.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/widgets.dart';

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
    return AppIconButton.panelHead(
      label: side == PanelSide.left
          ? moveTerminalRightLabel
          : moveTerminalLeftLabel,
      icon: AppIconKind.panel,
      onPressed: onMoved,
    );
  }
}
