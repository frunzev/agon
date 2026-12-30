import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/scope_rules.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/scripted_node_transport.dart';
import 'support/simulated_node_replies.dart';
import 'support/workflow_workspace_rig.dart';

const String _saveCommand = 'save_workflow';

WorkspaceId _findSealingWorkspaceId(WorkflowWorkspaceRig rig) {
  final Iterable<SimulatedCommand> sentCommands = rig.transport.exchanges.map(
    (RecordedExchange exchange) =>
        jsonDecode(exchange.inputJson) as SimulatedCommand,
  );
  final SimulatedCommand saving = sentCommands.singleWhere(
    (SimulatedCommand command) => command['command'] == _saveCommand,
  );
  return WorkspaceId(saving['workspace_id']! as String);
}

void main() {
  test('test_node_backed_workflow_repository_save_workflow_property_right_'
      'after_a_switch_it_is_sealed_for_a_workspace_that_has_it', () async {
    final Random random = seededRandom(1270901);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowWorkspaceRig rig = openWorkflowWorkspaceRig(random);
      await rig.repository.load();
      final List<Workflow> listed = rig.repository.listWorkflows();
      if (listed.isEmpty) {
        rig.repository.dispose();
        continue;
      }

      final Workflow workflow = pickOne(random, listed);
      final WorkspaceId openWorkspaceId = pickOne(random, rig.workspaceIds);
      await rig.workspaces.repository.switchWorkspace(openWorkspaceId);
      await rig.repository.saveWorkflow(workflow);

      final WorkspaceId sealingWorkspaceId = _findSealingWorkspaceId(rig);
      expect(rig.workspaceIds, contains(sealingWorkspaceId));
      expect(
        includesWorkspace(workflow.availability, sealingWorkspaceId),
        isTrue,
      );
      if (includesWorkspace(workflow.availability, openWorkspaceId)) {
        expect(sealingWorkspaceId, openWorkspaceId);
      }
      await pumpEventQueue();
      rig.repository.dispose();
    }
  });
}
