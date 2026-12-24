import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/place_offers.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

StatusLabel buildRunStateLabel({
  required Run run,
  required ListedTask listed,
  required List<Runner> runners,
}) {
  final bool waitsForUser =
      listed.approval != null ||
      listed.question != null ||
      run.status == RunStatus.waitingForApproval;
  if (waitsForUser) {
    return const StatusLabel(
      text: 'Waiting for you',
      tone: StatusTone.attention,
      icon: AppIconKind.person,
    );
  }
  if (listed.keptBranches.isNotEmpty) {
    return const StatusLabel(
      text: 'Not pushed',
      tone: StatusTone.normal,
      icon: AppIconKind.offline,
    );
  }
  final bool waitsForRunner =
      run.status == RunStatus.queued ||
      isWaitingForPlace(
        run: run,
        place: listed.task.agentPlace,
        runners: runners,
      );
  if (waitsForRunner) {
    return const StatusLabel(
      text: 'Waiting for a runner',
      tone: StatusTone.attention,
      icon: AppIconKind.clock,
    );
  }
  return _describeProgress(run.status);
}

StatusLabel _describeProgress(RunStatus status) {
  return switch (status) {
    RunStatus.failed => const StatusLabel(
      text: 'Failed',
      tone: StatusTone.danger,
      icon: AppIconKind.alert,
    ),
    RunStatus.cancelled => const StatusLabel(
      text: 'Stopped',
      tone: StatusTone.muted,
      icon: AppIconKind.stop,
    ),
    RunStatus.done => const StatusLabel(
      text: 'Done',
      tone: StatusTone.muted,
      icon: AppIconKind.check,
    ),
    RunStatus.queued ||
    RunStatus.running ||
    RunStatus.waitingForApproval => const StatusLabel(
      text: 'Running',
      tone: StatusTone.normal,
      icon: AppIconKind.online,
    ),
  };
}
