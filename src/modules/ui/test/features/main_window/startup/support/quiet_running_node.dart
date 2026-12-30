import 'package:agent_orchestration/features/main_window/startup/running_node.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

import '../../../../shared/bridge/node/support/feed_poll_transport.dart';
import '../../../../shared/bridge/support/scripted_node_transport.dart';
import '../../../../shared/data/node_backed/support/synchronization_rig.dart';

const String _stopRequestInput = '';

final class _QuietNodeAnswers {
  const _QuietNodeAnswers({required this.stopReply});

  final String stopReply;

  String answer(String inputJson) {
    if (inputJson == _stopRequestInput) {
      return stopReply;
    }
    final int afterSequence = readPolledAfterSequence(inputJson);
    return encodeEventsReply(<Object?>[], latestSequence: afterSequence);
  }
}

final class QuietRunningNode {
  QuietRunningNode({required String stopReply})
    : transport = ScriptedNodeTransport(
        answer: _QuietNodeAnswers(stopReply: stopReply).answer,
      );

  final ScriptedNodeTransport transport;

  RunningNode build() {
    return RunningNode(
      transport: transport,
      synchronization: NodeSynchronization(
        channel: NodeCommandChannel(transport: transport),
        repositoriesInLoadOrder: <NodeSynchronized>[],
        retryDelay: Duration.zero,
        recheckAppServer: AppServerRecheckCounter().recheck,
      ),
    );
  }
}
