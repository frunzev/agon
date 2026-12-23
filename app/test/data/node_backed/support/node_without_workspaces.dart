import 'dart:math';

import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/node_backed.dart';

import '../../../support/memory_workspace_choice_store.dart';
import 'simulated_node_replies.dart';
import 'simulated_work_node.dart';
import 'task_repository_rig.dart';

const Duration _retryInterval = Duration(seconds: 30);

typedef NodeWithoutWorkspaces = ({
  SimulatedWorkNode node,
  NodeCommandChannel channel,
  NodeBackedWorkspaceRepository workspaces,
});

NodeWithoutWorkspaces openNodeWithoutWorkspaces(
  Random random, {
  required String thisDeviceId,
}) {
  final SimulatedWorkNode simulated = SimulatedWorkNode(
    thisDeviceId: thisDeviceId,
  );
  seedTasksWithRuns(random, simulated);
  final NodeCommandChannel channel = buildSimulatedChannel(simulated.answer);
  return (
    node: simulated,
    channel: channel,
    workspaces: NodeBackedWorkspaceRepository(
      channel: channel,
      clock: FixedClock(taskRigMoment),
      retryInterval: _retryInterval,
      choiceStore: MemoryWorkspaceChoiceStore(chosenWorkspaceId: null),
    ),
  );
}
