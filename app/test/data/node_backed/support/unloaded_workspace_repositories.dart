import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/node_backed.dart';

import '../../../support/memory_workspace_choice_store.dart';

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
