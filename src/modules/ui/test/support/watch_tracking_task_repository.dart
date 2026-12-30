import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:flutter/foundation.dart';

base class WatchTrackingTaskRepository implements TaskRepository {
  WatchTrackingTaskRepository({required TaskRepository stored})
    : _stored = stored;

  final TaskRepository _stored;
  final Map<RunId, int> _watcherCounts = <RunId, int>{};

  bool isWatchingRun(RunId runId) => _countWatchers(runId) > 0;

  @override
  void addListener(VoidCallback listener) => _stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    _stored.removeListener(listener);
  }

  @override
  List<Task> listTasks() => _stored.listTasks();

  @override
  Task findTask(TaskId taskId) => _stored.findTask(taskId);

  @override
  List<Run> listRuns(TaskId taskId) => _stored.listRuns(taskId);

  @override
  Run findRun(RunId runId) => _stored.findRun(runId);

  @override
  Future<Run> refreshRun(RunId runId) => _stored.refreshRun(runId);

  @override
  Future<Task> createTask(TaskDraft draft) => _stored.createTask(draft);

  @override
  Future<Task> updateTask(TaskId taskId, TaskDraft draft) {
    return _stored.updateTask(taskId, draft);
  }

  @override
  Future<Run> startTask(TaskId taskId) => _stored.startTask(taskId);

  @override
  Future<Run> cancelRun(RunId runId) => _stored.cancelRun(runId);

  @override
  Future<Run> retryRun(RunId runId) => _stored.retryRun(runId);

  @override
  Future<void> deleteTask(TaskId taskId) => _stored.deleteTask(taskId);

  @override
  void watchRun(RunId runId) {
    _watcherCounts[runId] = _countWatchers(runId) + 1;
    _stored.watchRun(runId);
  }

  @override
  void stopWatchingRun(RunId runId) {
    _watcherCounts[runId] = _countWatchers(runId) - 1;
    _stored.stopWatchingRun(runId);
  }

  int _countWatchers(RunId runId) => _watcherCounts[runId] ?? 0;
}
