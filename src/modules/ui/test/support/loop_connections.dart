import 'package:agent_orchestration/shared/data/models/workflow.dart';

List<AgentConnection> listLoopConnections(Workflow workflow) {
  return <AgentConnection>[
    for (final AgentConnection connection in workflow.connections)
      if (connection.isLoop) connection,
  ];
}
