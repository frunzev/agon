import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';

import 'held_next_reply_transport.dart';
import 'node_backed_harness.dart';
import 'task_repository_rig.dart';

typedef HeldReplyTaskRepositories = ({
  NodeBackedJobRepository jobs,
  NodeBackedTaskRepository tasks,
});

HeldReplyTaskRepositories buildHeldReplyTaskRepositories({
  required HeldNextReplyTransport transport,
  required Duration livePollInterval,
}) {
  final NodeCommandChannel channel = NodeCommandChannel(transport: transport);
  final WorkspaceRepository workspaces = buildSingleWorkspaceRepository();
  final NodeBackedJobRepository jobs = NodeBackedJobRepository(
    channel: channel,
    workspaceRepository: workspaces,
    clock: FixedClock(taskRigMoment),
  );
  final NodeBackedTaskRepository tasks = buildRigTaskRepository(
    channel: channel,
    workspaces: workspaces,
    jobs: jobs,
    livePollInterval: livePollInterval,
  );
  return (jobs: jobs, tasks: tasks);
}
