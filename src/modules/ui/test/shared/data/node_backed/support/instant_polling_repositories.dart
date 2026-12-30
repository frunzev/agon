import 'dart:math';

import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../bridge/support/scripted_node_transport.dart';
import 'node_backed_harness.dart';
import 'projects_of_one_workspace.dart';
import 'simulated_node_replies.dart';

const int _waitLimit = 400;
const int _settlingSteps = 5;
const Duration livePollingWaitStep = Duration(milliseconds: 1);

typedef TaskChatRepositories = ({
  NodeBackedTaskRepository tasks,
  NodeBackedChatRepository chat,
});

NodeBackedTaskRepository buildInstantPollingTaskRepository({
  required NodeAnswer answer,
  required WorkspaceRepository workspaces,
  required Clock clock,
}) {
  return NodeBackedTaskRepository(
    clock: clock,
    channel: buildSimulatedChannel(answer),
    workspaceRepository: workspaces,
    livePollInterval: Duration.zero,
    jobRepository: NodeBackedJobRepository(
      channel: buildSimulatedChannel(answer),
      workspaceRepository: workspaces,
      clock: const SystemClock(),
    ),
  );
}

TaskChatRepositories buildInstantPollingTaskChatRepositories({
  required NodeAnswer answer,
  required WorkspaceRepository workspaces,
}) {
  final NodeBackedTaskRepository tasks = buildInstantPollingTaskRepository(
    answer: answer,
    workspaces: workspaces,
    clock: const SystemClock(),
  );
  final NodeBackedChatRepository chat = NodeBackedChatRepository(
    channel: buildSimulatedChannel(answer),
    runSource: tasks,
    projectRepository: ProjectsOfOneWorkspace(
      workspaces.currentWorkspace().id,
    ),
  );
  return (tasks: tasks, chat: chat);
}

Future<Run> startRandomTaskRun(Random random, TaskRepository tasks) async {
  final Task task = await tasks.createTask(randomTaskDraft(random));
  return await tasks.startTask(task.id);
}

Future<void> waitUntilLivePollingReaches(bool Function() isReached) async {
  for (int i = 0; i < _waitLimit; i += 1) {
    if (isReached()) {
      return;
    }
    await Future<void>.delayed(livePollingWaitStep);
  }
  fail('the live polling did not reach the expected point in time');
}

Future<void> settleLivePolling() async {
  for (int i = 0; i < _settlingSteps; i += 1) {
    await Future<void>.delayed(livePollingWaitStep);
  }
}
