import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import 'held_next_reply_transport.dart';
import 'task_repository_rig.dart';

typedef HeldReplyTaskRepositories = ({
  NodeBackedJobRepository jobs,
  NodeBackedTaskRepository tasks,
});

HeldReplyTaskRepositories buildHeldReplyTaskRepositories({
  required HeldNextReplyTransport transport,
  required Duration livePollInterval,
}) {
  final SingleWorkspaceRepositories repositories =
      buildSingleWorkspaceRepositories(
        channel: NodeCommandChannel(transport: transport),
        livePollInterval: livePollInterval,
      );
  return (jobs: repositories.jobs, tasks: repositories.tasks);
}
