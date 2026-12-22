import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/startup/running_node.dart';

import '../../bridge/node/support/feed_poll_transport.dart';
import '../../bridge/support/scripted_node_transport.dart';
import '../../data/node_backed/support/synchronization_rig.dart';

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
