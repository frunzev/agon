import 'dart:math';

import 'package:agent_orchestration/data/fakes/fake_task_work.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'support/job_inputs.dart';
import 'support/startable_drafts.dart';
import 'support/watched_work_rigs.dart';
import 'support/workspace_work_picks.dart';
import 'support/workspace_work_rig.dart';

const String _typePrefix = 'test_fake_task_work';
const int _iterations = 25;
const WorkflowId _usedWorkflowId = WorkflowId('workflow-used-elsewhere');

Task _storeWorkflowTaskLike(HiddenWorkRig built) {
  final Task task = Task.fromDraft(
    id: TaskId('${built.hidden.id.value}-workflow'),
    draft: replaceDraftDoer(
      built.hidden.toDraft(),
      const WorkflowDoer(_usedWorkflowId),
    ),
    schedule: built.hidden.schedule,
    status: TaskStatus.toDo,
    createdAt: built.hidden.createdAt,
  );
  built.rig.fakeTasks.storeTask(task);
  return task;
}

FakeTaskWork _buildWork(WorkspaceWorkRig rig) {
  return FakeTaskWork(taskRepository: rig.fakeTasks);
}

void main() {
  test('${_typePrefix}_new_property_changes_nothing', () async {
    final Random random = seededRandom(78101);
    for (int i = 0; i < _iterations; i += 1) {
      final WatchedWorkRig watched = await buildWatchedWorkRig(random);

      _buildWork(watched.rig);

      expectWatchedWorkUnchanged(watched);
      await closeWorkspaceWorkRig(watched.rig);
    }
  });

  test(
    '${_typePrefix}_new_property_two_views_of_one_repository_agree',
    () async {
      await checkEachHiddenWorkRig(
        seed: 78102,
        iterations: _iterations,
        check: (HiddenWorkRig built) async {
          await built.rig.fakeTasks.startTask(built.hidden.id);
          final Set<ProjectId> projects = <ProjectId>{built.hidden.projectId};

          expect(
            _buildWork(built.rig).hasActiveRunInProjects(projects),
            _buildWork(built.rig).hasActiveRunInProjects(projects),
          );
        },
      );
    },
  );

  test('${_typePrefix}_new_property_sees_work_stored_after_it', () async {
    await checkEachHiddenWorkRig(
      seed: 78103,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final FakeTaskWork work = _buildWork(built.rig);
        expect(work.isWorkflowInUse(_usedWorkflowId), isFalse);

        _storeWorkflowTaskLike(built);

        expect(work.isWorkflowInUse(_usedWorkflowId), isTrue);
      },
    );
  });

  test('${_typePrefix}_is_workflow_in_use_property_counts_work_of_every_'
      'workspace', () async {
    await checkEachHiddenWorkRig(
      seed: 78104,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final Task stored = _storeWorkflowTaskLike(built);

        expect(listHiddenWork(built.rig), contains(stored));
        expect(_buildWork(built.rig).isWorkflowInUse(_usedWorkflowId), isTrue);
      },
    );
  });

  test('${_typePrefix}_is_workflow_in_use_property_one_agent_work_never_'
      'counts', () async {
    final Random random = seededRandom(78105);
    for (int i = 0; i < _iterations; i += 1) {
      final WorkspaceWorkRig rig = await buildWorkspaceWorkRig(random);

      expect(_buildWork(rig).isWorkflowInUse(_usedWorkflowId), isFalse);
      await closeWorkspaceWorkRig(rig);
    }
  });

  test('${_typePrefix}_is_workflow_in_use_property_frees_after_the_user_'
      'is_deleted', () async {
    await checkEachHiddenWorkRig(
      seed: 78106,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final Task stored = _storeWorkflowTaskLike(built);

        await built.rig.fakeTasks.deleteTask(stored.id);

        expect(
          _buildWork(built.rig).isWorkflowInUse(_usedWorkflowId),
          isFalse,
        );
      },
    );
  });

  test('${_typePrefix}_has_active_run_in_projects_property_sees_hidden_'
      'runs', () async {
    await checkEachHiddenWorkRig(
      seed: 78107,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        await built.rig.fakeTasks.startTask(built.hidden.id);

        expect(
          _buildWork(built.rig)
              .hasActiveRunInProjects(<ProjectId>{built.hidden.projectId}),
          isTrue,
        );
      },
    );
  });

  test('${_typePrefix}_has_active_run_in_projects_property_no_projects_'
      'no_runs', () async {
    await checkEachHiddenWorkRig(
      seed: 78108,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        await built.rig.fakeTasks.startTask(built.hidden.id);

        expect(
          _buildWork(built.rig).hasActiveRunInProjects(const <ProjectId>{}),
          isFalse,
        );
      },
    );
  });

  test('${_typePrefix}_has_active_run_in_projects_property_finished_runs_'
      'do_not_count', () async {
    await checkEachHiddenWorkRig(
      seed: 78109,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final Run run = await built.rig.fakeTasks.startTask(built.hidden.id);
        await built.rig.fakeTasks.cancelRun(run.id);

        expect(
          _buildWork(built.rig)
              .hasActiveRunInProjects(<ProjectId>{built.hidden.projectId}),
          isFalse,
        );
      },
    );
  });

  test('${_typePrefix}_remove_work_in_projects_property_removes_hidden_'
      'tasks_and_jobs', () async {
    await checkEachHiddenWorkRig(
      seed: 78110,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final ProjectId projectId = built.hidden.projectId;

        await _buildWork(built.rig)
            .removeWorkInProjects(<ProjectId>{projectId});

        for (final Task task in built.rig.fakeTasks.listTasksAndJobs()) {
          expect(task.projectId, isNot(projectId));
        }
      },
    );
  });

  test('${_typePrefix}_remove_work_in_projects_property_keeps_other_'
      'projects', () async {
    await checkEachHiddenWorkRig(
      seed: 78111,
      iterations: _iterations,
      check: (HiddenWorkRig built) async {
        final ProjectId projectId = built.hidden.projectId;
        final List<String> kept = describeTaskIds(<Task>[
          for (final Task task in built.rig.fakeTasks.listTasksAndJobs())
            if (task.projectId != projectId) task,
        ]);

        await _buildWork(built.rig)
            .removeWorkInProjects(<ProjectId>{projectId});

        expect(describeTaskIds(built.rig.fakeTasks.listTasksAndJobs()), kept);
      },
    );
  });

  test(
    '${_typePrefix}_remove_work_in_projects_property_is_idempotent',
    () async {
      await checkEachHiddenWorkRig(
        seed: 78112,
        iterations: _iterations,
        check: (HiddenWorkRig built) async {
          final Set<ProjectId> projects = <ProjectId>{built.hidden.projectId};
          final FakeTaskWork work = _buildWork(built.rig);
          await work.removeWorkInProjects(projects);
          final List<Task> after = built.rig.fakeTasks.listTasksAndJobs();

          await work.removeWorkInProjects(projects);

          expect(
            identical(built.rig.fakeTasks.listTasksAndJobs(), after),
            isTrue,
          );
        },
      );
    },
  );
}
