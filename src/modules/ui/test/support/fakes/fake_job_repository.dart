import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter/foundation.dart';

import '../fakes.dart';
import '../rules/task_titles.dart';
import 'fake_task_lookups.dart';

const String _jobKind = 'job';
const String _createdJobPrefix = 'created-job-';

final class FakeJobRepository implements JobRepository {
  FakeJobRepository({
    required FakeTaskRepository taskRepository,
    required Clock clock,
  }) : _taskRepository = taskRepository,
       _clock = clock;

  final FakeTaskRepository _taskRepository;
  final Clock _clock;
  int _createdJobCount = 0;

  @override
  void addListener(VoidCallback listener) {
    _taskRepository.addListener(listener);
  }

  @override
  void removeListener(VoidCallback listener) {
    _taskRepository.removeListener(listener);
  }

  @override
  List<Task> listJobs() {
    return List<Task>.unmodifiable(<Task>[
      for (final Task task
          in _taskRepository.listTasksAndJobsInCurrentWorkspace())
        if (task.schedule != null) task,
    ]);
  }

  @override
  Task findJob(TaskId jobId) {
    return findRecord(
      listJobs(),
      matches: (Task job) => job.id == jobId,
      kind: _jobKind,
      identifier: jobId.value,
    );
  }

  @override
  Future<Task> createJob(JobDraft draft) async {
    requireTaskTitle(draft.task.title);
    _taskRepository.refuseDraftOutsideCurrentWorkspace(draft.task);
    final Task job = Task.fromDraft(
      id: _claimUnusedJobId(),
      draft: draft.task,
      schedule: draft.schedule,
      status: TaskStatus.toDo,
      createdAt: _clock.now(),
    );

    _taskRepository.storeTask(job);
    return job;
  }

  @override
  Future<Task> updateJob(TaskId jobId, JobDraft draft) async {
    requireTaskTitle(draft.task.title);
    _taskRepository.refuseDraftOutsideCurrentWorkspace(draft.task);
    final Task existing = findTaskIn(
      _taskRepository.listTasksAndJobs(),
      jobId,
    );
    final Task updated = Task.fromDraft(
      id: existing.id,
      draft: draft.task,
      schedule: draft.schedule,
      status: existing.status,
      createdAt: existing.createdAt,
    );

    _taskRepository.storeTask(updated);
    return updated;
  }

  @override
  Future<void> deleteJob(TaskId jobId) async {
    findJob(jobId);
    await _taskRepository.deleteTask(jobId);
  }

  TaskId _claimUnusedJobId() {
    TaskId candidate;
    do {
      _createdJobCount += 1;
      candidate = TaskId('$_createdJobPrefix$_createdJobCount');
    } while (_isStored(candidate));
    return candidate;
  }

  bool _isStored(TaskId taskId) {
    final List<Task> records = _taskRepository.listTasksAndJobs();
    return records.any((Task record) => record.id == taskId);
  }
}
