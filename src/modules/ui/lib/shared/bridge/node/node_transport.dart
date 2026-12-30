import 'package:agent_orchestration/shared/bridge/native/node_entry_point.dart';

abstract interface class NodeTransport {
  Future<String> exchange({
    required NodeEntryPoint entryPoint,
    required String inputJson,
  });

  Future<String> stop();
}
