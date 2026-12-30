import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/bridge/commands/workflow_commands.dart';

import '../../../support/random_inputs.dart';
import 'command_shape.dart';
import 'node_json_primitives.dart';
import 'random_typed_values.dart';
import 'random_work_json.dart';

const List<CommandShape> workflowCommandShapes = <CommandShape>[
  CommandShape(
    commandName: 'list_workflows',
    argumentFields: <String>{'workspace_id'},
    buildCommand: _buildListWorkflows,
    buildReplyJson: _randomWorkflowViewsJson,
    encodeReply: encodeListReply,
  ),
  CommandShape(
    commandName: 'create_workflow',
    argumentFields: <String>{
      'workspace_id',
      'name',
      'availability',
      'agents',
      'connections',
    },
    buildCommand: _buildCreateWorkflow,
    buildReplyJson: randomWorkflowViewJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'save_workflow',
    argumentFields: <String>{'workspace_id', 'workflow'},
    buildCommand: _buildSaveWorkflow,
    buildReplyJson: randomWorkflowViewJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'sign_workflow',
    argumentFields: <String>{'workflow_id', 'fingerprint'},
    buildCommand: _buildSignWorkflow,
    buildReplyJson: randomWorkflowViewJson,
    encodeReply: encodeValueReply,
  ),
  CommandShape(
    commandName: 'discard_workflow_change',
    argumentFields: <String>{'workflow_id'},
    buildCommand: _buildDiscardWorkflowChange,
    buildReplyJson: randomWorkflowViewJson,
    encodeReply: encodeValueReply,
  ),
];

NodeCommand<Object?> _buildListWorkflows(Random random) {
  return ListWorkflowsCommand(workspaceId: randomWorkspaceId(random));
}

NodeCommand<Object?> _buildCreateWorkflow(Random random) {
  final Workflow workflow = decodeWorkflow(randomWorkflowJson(random));
  return CreateWorkflowCommand(
    workspaceId: randomWorkspaceId(random),
    workflowName: workflow.name,
    availability: workflow.availability,
    agents: workflow.agents,
    connections: workflow.connections,
  );
}

NodeCommand<Object?> _buildSaveWorkflow(Random random) {
  return SaveWorkflowCommand(
    workspaceId: randomWorkspaceId(random),
    workflow: decodeWorkflow(randomWorkflowJson(random)),
  );
}

NodeCommand<Object?> _buildSignWorkflow(Random random) {
  return SignWorkflowCommand(
    workflowId: randomWorkflowId(random),
    fingerprint: randomText(random),
  );
}

NodeCommand<Object?> _buildDiscardWorkflowChange(Random random) {
  return DiscardWorkflowChangeCommand(workflowId: randomWorkflowId(random));
}

List<Object?> _randomWorkflowViewsJson(Random random) {
  return randomListOf(random, randomWorkflowViewJson);
}
