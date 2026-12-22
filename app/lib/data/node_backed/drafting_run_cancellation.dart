import 'package:agent_orchestration/bridge/codecs/run_values.dart' as node;
import 'package:agent_orchestration/bridge/commands/run_commands.dart';
import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/node_backed/mapping.dart';
import 'package:agent_orchestration/data/node_backed/node_command_execution.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';

Future<void> cancelLatestDraftingRun({
  required NodeCommandChannel channel,
  required TaskId draftingTaskId,
  required String noRunProblem,
}) async {
  final List<node.Run> runs = await executeNodeCommand(
    channel,
    ListRunsCommand(taskId: draftingTaskId),
  );
  final node.Run? draftingRun = findLatestRun(runs);
  if (draftingRun == null) {
    throw PeopleFacingRefusal(noRunProblem);
  }

  await executeNodeCommand(channel, CancelRunCommand(runId: draftingRun.id));
}
