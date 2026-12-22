import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/codecs/task_values.dart' as node;
import 'package:agent_orchestration/bridge/commands/task_commands.dart'
    as node;
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/node_backed/mapping.dart';

import '../../bridge/support/node_json_primitives.dart';
import '../../bridge/support/random_work_json.dart';
import '../../support/random_inputs.dart';

node.Task _randomWireTask(Random random) {
  return node.decodeTask(randomTaskJson(random));
}

void main() {
  test('test_map_task_draft_to_node_property_keeps_every_field', () {
    final Random random = seededRandom(9503);
    for (int i = 0; i < propertyIterations; i += 1) {
      final TaskDraft draft = _randomWireTask(random).toDraft();
      final WorkspaceId workspaceId = WorkspaceId(randomUuidText(random));
      final node.TaskArguments arguments = mapTaskDraftToNode(
        draft: draft,
        workspaceId: workspaceId,
      );

      expect(arguments.workspaceId, workspaceId);
      expect(arguments.projectId, draft.projectId);
      expect(arguments.title, draft.title);
      expect(arguments.details, draft.details);
      expect(arguments.doer, draft.doer);
      expect(arguments.runsOn, draft.runsOn);
      expect(arguments.skills, draft.skills);
      expect(arguments.usesAutomaticSkills, draft.usesAutomaticSkills);
      expect(arguments.approvalPolicy, draft.approvalPolicy);
    }
  });
}
