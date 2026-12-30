import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';

sealed class StartupStage {
  const StartupStage();
}

final class StartupWaiting extends StartupStage {
  const StartupWaiting();
}

final class StartupFailed extends StartupStage {
  const StartupFailed(this.problem, {required this.oldCopy});

  final Object problem;
  final OldCopy? oldCopy;
}

final class StartupFinished extends StartupStage {
  const StartupFinished(this.started);

  final StartedApp started;
}
