import 'package:agent_orchestration/features/main_window/startup/node_lifecycle.dart';
import 'package:agent_orchestration/shared/bridge/node/node_transport.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';

final class RunningNode {
  const RunningNode({required this.transport, required this.synchronization});

  final NodeTransport transport;
  final NodeSynchronization synchronization;

  Future<void> stop() async {
    await synchronization.stop();
    await stopNode(transport);
  }
}
