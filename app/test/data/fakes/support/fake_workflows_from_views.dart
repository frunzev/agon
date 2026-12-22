import 'package:agent_orchestration/bridge/codecs/workflow_views.dart' as node;
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/node_backed/mapping.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';

import 'workflow_inputs.dart';

FakeWorkflowRepository buildFakeWorkflowsFromViews(
  List<node.WorkflowView> views, {
  required WorkspaceRepository workspaceRepository,
}) {
  return buildWorkflowRepositoryIn(
    workflows: <Workflow>[
      for (final node.WorkflowView view in views) mapWorkflowFromNode(view),
    ],
    changes: <WorkflowChange>[
      for (final node.WorkflowView view in views)
        ?mapPendingChangeFromNode(view),
    ],
    workspaceRepository: workspaceRepository,
  );
}
