import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';

const Set<String> _nameFieldLabels = <String>{'Title', 'Name'};

final class AgonWork {
  AgonWork({
    required this.kind,
    required this.heading,
    required List<ItemField> fields,
    required List<WorkflowAgent> steps,
    required List<AgentConnection> connections,
  }) : fields = List<ItemField>.unmodifiable(fields),
       steps = List<WorkflowAgent>.unmodifiable(steps),
       connections = List<AgentConnection>.unmodifiable(connections);

  final AgonItemKind kind;
  final String heading;
  final List<ItemField> fields;
  final List<WorkflowAgent> steps;
  final List<AgentConnection> connections;

  String? get name {
    for (final ItemField field in fields) {
      if (_nameFieldLabels.contains(field.label)) {
        return field.text;
      }
    }
    return null;
  }

  List<ItemField> get otherFields {
    return <ItemField>[
      for (final ItemField field in fields)
        if (!_nameFieldLabels.contains(field.label)) field,
    ];
  }

  Iterable<WorkflowAgentId> get stepIds {
    return steps.map((WorkflowAgent step) => step.id);
  }

  List<AgentConnection> get drawnConnections {
    final Set<WorkflowAgentId> drawnStepIds = stepIds.toSet();
    return <AgentConnection>[
      for (final AgentConnection connection in connections)
        if (drawnStepIds.contains(connection.from) &&
            drawnStepIds.contains(connection.to))
          connection,
    ];
  }

  AgonWork copyWith({
    required List<ItemField> fields,
    required List<WorkflowAgent> steps,
  }) {
    return AgonWork(
      kind: kind,
      heading: heading,
      fields: fields,
      steps: steps,
      connections: connections,
    );
  }
}
