import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/code_point_order.dart';

const int _firstRemainingIndex = 0;
List<AgentConnection> listForwardConnections(Workflow workflow) {
  return <AgentConnection>[
    for (final AgentConnection connection in workflow.connections)
      if (!connection.isLoop) connection,
  ];
}

int _compareCanvasOrder(WorkflowAgent first, WorkflowAgent second) {
  final int verticalOrder = first.position.vertical.compareTo(
    second.position.vertical,
  );
  if (verticalOrder != 0) {
    return verticalOrder;
  }

  final int horizontalOrder = first.position.horizontal.compareTo(
    second.position.horizontal,
  );
  if (horizontalOrder != 0) {
    return horizontalOrder;
  }

  final int nameOrder = compareCodePoints(first.name, second.name);
  if (nameOrder != 0) {
    return nameOrder;
  }
  return first.id.value.compareTo(second.id.value);
}

bool _isReady(
  WorkflowAgent agent,
  Set<WorkflowAgentId> orderedIds,
  List<AgentConnection> connections,
) {
  for (final AgentConnection connection in connections) {
    final bool feedsAgent = connection.to == agent.id;
    if (feedsAgent && !orderedIds.contains(connection.from)) {
      return false;
    }
  }
  return true;
}

int? findReadyIndex(
  List<WorkflowAgent> remaining,
  Set<WorkflowAgentId> orderedIds,
  List<AgentConnection> connections,
) {
  for (int index = 0; index < remaining.length; index += 1) {
    if (_isReady(remaining[index], orderedIds, connections)) {
      return index;
    }
  }
  return null;
}

List<WorkflowAgent> orderAgents(Workflow workflow) {
  final List<WorkflowAgent> remaining = List<WorkflowAgent>.of(
    workflow.agents,
  );
  remaining.sort(_compareCanvasOrder);
  final List<AgentConnection> forward = listForwardConnections(workflow);
  final List<WorkflowAgent> ordered = <WorkflowAgent>[];
  final Set<WorkflowAgentId> orderedIds = <WorkflowAgentId>{};

  while (remaining.isNotEmpty) {
    final int readyIndex =
        findReadyIndex(remaining, orderedIds, forward) ?? _firstRemainingIndex;
    final WorkflowAgent next = remaining.removeAt(readyIndex);
    ordered.add(next);
    orderedIds.add(next.id);
  }

  return ordered;
}

bool reachesForward(
  Workflow workflow, {
  required WorkflowAgentId from,
  required WorkflowAgentId to,
}) {
  final List<WorkflowAgentId> waiting = <WorkflowAgentId>[from];
  final Set<WorkflowAgentId> visited = <WorkflowAgentId>{};
  final List<AgentConnection> forward = listForwardConnections(workflow);

  while (waiting.isNotEmpty) {
    final WorkflowAgentId current = waiting.removeLast();
    if (current == to) {
      return true;
    }
    if (!visited.add(current)) {
      continue;
    }
    for (final AgentConnection connection in forward) {
      if (connection.from == current) {
        waiting.add(connection.to);
      }
    }
  }

  return false;
}

bool pointsBack(Workflow workflow, AgentConnection connection) {
  return reachesForward(workflow, from: connection.to, to: connection.from);
}
