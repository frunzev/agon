import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/workflow_builder/agent_node_box.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

Finder findStepBox(WorkflowAgentId stepId) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is AgentNodeBox && widget.node.stepId == stepId,
  );
}
