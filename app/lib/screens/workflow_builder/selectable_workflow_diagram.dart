import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/workflow_builder/builder_selection.dart';
import 'package:agent_orchestration/screens/workflow_builder/editable_workflow_diagram.dart';

class SelectableWorkflowDiagram extends StatelessWidget {
  const SelectableWorkflowDiagram({
    required this.workflow,
    required this.selection,
    required this.deviceNames,
    required this.onSelected,
    required this.onAgentMoved,
    required this.onAgentsConnected,
    super.key,
  });

  final Workflow workflow;
  final BuilderSelection? selection;
  final DeviceNames deviceNames;
  final ValueChanged<BuilderSelection?> onSelected;
  final AgentMoved onAgentMoved;
  final ValueChanged<AgentConnection> onAgentsConnected;

  @override
  Widget build(BuildContext context) {
    return EditableWorkflowDiagram(
      workflow: workflow,
      selection: selection,
      deviceNames: deviceNames,
      onAgentSelected: _selectStep,
      onConnectionSelected: _selectConnection,
      onSelectionCleared: _clearSelection,
      onAgentMoved: onAgentMoved,
      onAgentsConnected: onAgentsConnected,
    );
  }

  void _selectStep(WorkflowAgentId agentId) {
    onSelected(SelectedStep(agentId));
  }

  void _selectConnection(AgentConnection connection) {
    onSelected(SelectedConnection(connection));
  }

  void _clearSelection() {
    onSelected(null);
  }
}
