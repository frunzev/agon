import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';

StatusLabel buildRunnerStatusLabel({
  required Runner runner,
  required RunnerReach reach,
}) {
  switch (reach) {
    case RunnerReach.offline:
      return const StatusLabel(
        text: 'Offline',
        tone: StatusTone.muted,
        icon: AppIconKind.offline,
      );
    case RunnerReach.unreachable:
      return const StatusLabel(
        text: 'Unreachable',
        tone: StatusTone.muted,
        icon: AppIconKind.offline,
      );
    case RunnerReach.reachable:
      return _describeReachedRunner(runner);
  }
}

StatusLabel _describeReachedRunner(Runner runner) {
  if (!runner.acceptingNewRuns) {
    return const StatusLabel(
      text: 'Paused',
      tone: StatusTone.muted,
      icon: AppIconKind.clock,
    );
  }
  return const StatusLabel(
    text: 'Online',
    tone: StatusTone.normal,
    icon: AppIconKind.online,
  );
}
