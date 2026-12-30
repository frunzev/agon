import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';

import 'fakes.dart';
import 'fakes/fake_task_lookups.dart';
import 'run_copies.dart';
import 'watch_tracking_task_repository.dart';

final class AnsweringTaskRepository extends WatchTrackingTaskRepository {
  AnsweringTaskRepository(FakeTaskRepository stored)
    : _fake = stored,
      super(stored: stored);

  final FakeTaskRepository _fake;
  final Map<RunId, Run> _answeredRuns = <RunId, Run>{};

  @override
  Run findRun(RunId runId) {
    final Run storedRun = _fake.findRun(runId);
    return _answeredRuns[runId] ?? storedRun;
  }

  @override
  Future<Run> refreshRun(RunId runId) async => findRun(runId);

  void endRun(RunId runId, RunStatus status, List<ChatMessage> chat) {
    final Run run = findRun(runId);
    showRun(
      copyRunWith(
        run,
        id: run.id,
        taskId: run.taskId,
        number: run.number,
        status: status,
        steps: run.steps,
        log: run.log,
        chat: chat,
      ),
    );
  }

  void showRun(Run run) {
    _answeredRuns[run.id] = run;
    _fake.storeTask(findTaskIn(_fake.listTasksAndJobs(), run.taskId));
  }
}
