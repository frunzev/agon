import 'package:agent_orchestration/features/workflows/design_workflow/agent_node_box.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_diagram.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

const Size tallDesktopSize = Size(1440, 1400);
Finder findDiagramNode(String name) {
  return find.ancestor(
    of: find.descendant(
      of: find.byType(WorkflowDiagram),
      matching: find.text(name),
    ),
    matching: find.byType(AgentNodeBox),
  );
}
