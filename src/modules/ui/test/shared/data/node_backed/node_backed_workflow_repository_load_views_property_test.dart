import 'dart:convert';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/scripted_node_transport.dart';
import 'support/catalog_workflow_rig.dart';
import 'support/workflow_sync_test_settings.dart';
import 'support/workflow_workspace_rig.dart';

const String _workspaceField = 'workspace_id';

void main() {
  test('${syncTestTypePrefix}_load_views_property_asks_only_for_the_current_'
      'workspace', () async {
    final Random random = seededRandom(90806);
    for (int i = 0; i < syncPropertyIterations; i += 1) {
      final WorkflowWorkspaceRig rig = openWorkflowWorkspaceRig(random);
      await rig.workspaces.repository.switchWorkspace(
        pickOne(random, rig.workspaceIds),
      );
      await pumpEventQueue();

      await rig.repository.load();

      final RecordedExchange last = rig.transport.exchanges.last;
      final Map<String, Object?> command =
          jsonDecode(last.inputJson) as Map<String, Object?>;
      expect(command[_workspaceField], currentRigWorkspaceId(rig).value);
      rig.repository.dispose();
    }
  });

  test(
    '${syncTestTypePrefix}_load_views_property_no_workspace_yet_lists_nothing_'
    'and_asks_nothing',
    () async {
      final Random random = seededRandom(90807);
      for (int i = 0; i < syncPropertyIterations; i += 1) {
        final CatalogWorkflowRig rig = openCatalogWorkflowRig(random);

        await rig.repository.load();

        expect(rig.repository.listWorkflows(), isEmpty);
        expect(rig.workflowTransport.exchanges, isEmpty);
        rig.repository.dispose();
      }
    },
  );

  test(
    '${syncTestTypePrefix}_load_views_property_workspaces_arriving_later_fill_'
    'the_listing',
    () async {
      final Random random = seededRandom(90808);
      for (int i = 0; i < syncPropertyIterations; i += 1) {
        final CatalogWorkflowRig rig = openCatalogWorkflowRig(random);
        await rig.repository.load();

        await rig.workspaces.load();
        await pumpEventQueue();

        expect(
          listShownWorkflowIds(rig.repository),
          predictListedWorkflowIds(
            rig.simulated,
            rig.workspaces.currentWorkspace().id,
          ),
        );
        rig.repository.dispose();
      }
    },
  );
}
