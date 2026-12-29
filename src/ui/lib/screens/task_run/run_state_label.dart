import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/step_text.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

StatusLabel buildRunStateLabel({
  required Run run,
  required ListedTask listed,
  required DeviceNames deviceNames,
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
  if (isWaitingForNextStep(run)) {
    return StatusLabel(
      text: describeStepWait(findCurrentStep(run), deviceNames),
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
    _ => const StatusLabel(
      text: 'Running',
      tone: StatusTone.normal,
      icon: AppIconKind.online,
    ),
  };
}
