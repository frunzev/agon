import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../../support/fixed_clock.dart';
import '../../../../support/memory_workspace_choice_store.dart';
import '../../../bridge/support/scripted_node_transport.dart';
import 'simulated_node_replies.dart';

const String _noNodeProblem = 'this test has no node for workspaces';
const Duration _retryInterval = Duration(seconds: 30);

NodeBackedWorkspaceRepository buildUnloadedWorkspaceRepository(
  NodeCommandChannel channel,
) {
  return NodeBackedWorkspaceRepository(
    channel: channel,
    clock: FixedClock(DateTime.utc(2026, 10, 31)),
    retryInterval: _retryInterval,
    choiceStore: MemoryWorkspaceChoiceStore(chosenWorkspaceId: null),
  );
}

NodeBackedWorkspaceRepository buildNeverLoadedWorkspaces() {
  return buildUnloadedWorkspaceRepository(
    buildSimulatedChannel((String _) => encodeErrorReply(_noNodeProblem)),
  );
}
