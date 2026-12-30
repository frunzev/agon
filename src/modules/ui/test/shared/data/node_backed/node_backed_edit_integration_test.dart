import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/memory_workspace_choice_store.dart';
import 'support/host_account_harness.dart';
import 'support/host_answer_waits.dart';
import 'support/small_task_drafts.dart';

const Duration _pollInterval = Duration(milliseconds: 100);
const String _lateAnswerProblem = 'the node did not answer in time';
const Timeout _integrationTimeout = Timeout(Duration(minutes: 3));
const String _keptAddress = 'github.com/example/site';
const String _removedAddress = 'github.com/example/docs';

node.Repository _buildRepository(String address) {
  return node.Repository(
    address: address,
    defaultBranch: 'main',
    agentAccess: node.AgentAccess.readOnly,
  );
}

void main() {
  test(
    'test_node_backed_edits_property_changes_reach_the_node',
    () async {
      final HostAccount host = await openHostAccount(
        repositories: <node.Repository>[
          _buildRepository(_keptAddress),
          _buildRepository(_removedAddress),
        ],
      );
      final NodeBackedWorkspaceRepository workspaces =
          NodeBackedWorkspaceRepository(
            channel: host.channel,
            clock: const SystemClock(),
            retryInterval: _pollInterval,
            choiceStore: MemoryWorkspaceChoiceStore(chosenWorkspaceId: null),
          );
      final NodeBackedJobRepository jobs = NodeBackedJobRepository(
        channel: host.channel,
        workspaceRepository: workspaces,
        clock: const SystemClock(),
      );
      final NodeBackedTaskRepository tasks = NodeBackedTaskRepository(
        clock: const SystemClock(),
        channel: host.channel,
        workspaceRepository: workspaces,
        livePollInterval: _pollInterval,
        jobRepository: jobs,
      );
      final NodeBackedProjectRepository projects = NodeBackedProjectRepository(
        channel: host.channel,
        workspaceRepository: workspaces,
      );
      addTearDown(tasks.dispose);
      addTearDown(jobs.dispose);
      addTearDown(projects.dispose);
      await workspaces.load();
      await projects.load();

      final Task created = await tasks.createTask(
        buildSmallTaskDraft(
          projectId: host.project.id,
          title: 'Fix the footer',
        ),
      );
      final Task renamed = await tasks.updateTask(
        created.id,
        buildSmallTaskDraft(
          projectId: host.project.id,
          title: 'Fix the header',
        ),
      );
      expect(renamed.id, created.id);
      expect(tasks.findTask(created.id).title, 'Fix the header');

      final Task job = await jobs.createJob(
        JobDraft(
          task: buildSmallTaskDraft(
            projectId: host.project.id,
            title: 'Nightly checks',
          ),
          schedule: DailySchedule(at: ScheduleTime(hour: 2, minute: 0)),
        ),
      );
      final Task moved = await jobs.updateJob(
        job.id,
        JobDraft(
          task: buildSmallTaskDraft(
            projectId: host.project.id,
            title: 'Weekly checks',
          ),
          schedule: WeeklySchedule(
            on: Weekday.monday,
            at: ScheduleTime(hour: 9, minute: 30),
          ),
        ),
      );
      expect(moved.schedule, isA<WeeklySchedule>());
      expect(jobs.findJob(job.id).title, 'Weekly checks');

      final Project trimmed = await projects.removeRepository(
        host.project.id,
        _removedAddress,
      );
      expect(
        trimmed.repositories.map((Repository kept) => kept.address),
        <String>[_keptAddress],
      );

      final Run run = await tasks.startTask(created.id);
      tasks.watchRun(run.id);
      await waitUntilTheHostAnswers(
        () => tasks.findRun(run.id).link == RunnerLink.unreachable,
        lateAnswerProblem: _lateAnswerProblem,
      );
      tasks.stopWatchingRun(run.id);
      expect(tasks.findRun(run.id).id, run.id);
    },
    skip: findHostLibrarySkipReason(),
    timeout: _integrationTimeout,
  );
}
