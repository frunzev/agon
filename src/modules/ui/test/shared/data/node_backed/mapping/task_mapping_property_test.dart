import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/random_typed_values.dart';
import '../../../bridge/support/random_work_json.dart';

const String _workspaceKey = 'workspace_id';
const List<String> _taskKeysSharedWithArguments = <String>[
  'project_id',
  'title',
  'details',
  'doer',
  'runs_on',
  'agent_place',
  'skills',
  'uses_automatic_skills',
  'approval_policy',
];

node.Task _randomWireTask(Random random) {
  return node.decodeTask(randomTaskJson(random));
}

void main() {
  test('test_map_task_draft_to_node_property_matches_the_task_json', () {
    final Random random = seededRandom(74007);

    for (int i = 0; i < propertyIterations; i += 1) {
      final node.Task wire = _randomWireTask(random);
      final TaskDraft draft = wire.toDraft();
      final WorkspaceId workspaceId = randomWorkspaceId(random);

      final Map<String, Object?> argumentsJson = mapTaskDraftToNode(
        draft: draft,
        workspaceId: workspaceId,
      ).toJson();

      final Map<String, Object?> taskJson = node.encodeTask(wire);
      for (final String key in _taskKeysSharedWithArguments) {
        expect(argumentsJson[key], taskJson[key], reason: key);
      }
      expect(argumentsJson[_workspaceKey], workspaceId.value);
      expect(argumentsJson.keys.toSet(), <String>{
        _workspaceKey,
        ..._taskKeysSharedWithArguments,
      });
    }
  });

  test(
    'test_map_task_draft_to_node_property_workspace_only_from_argument',
    () {
      final Random random = seededRandom(74008);

      for (int i = 0; i < propertyIterations; i += 1) {
        final TaskDraft draft = _randomWireTask(random).toDraft();
        final WorkspaceId firstWorkspaceId = randomWorkspaceId(random);
        final WorkspaceId secondWorkspaceId = randomWorkspaceId(random);

        final Map<String, Object?> firstJson = mapTaskDraftToNode(
          draft: draft,
          workspaceId: firstWorkspaceId,
        ).toJson();
        final Map<String, Object?> secondJson = mapTaskDraftToNode(
          draft: draft,
          workspaceId: secondWorkspaceId,
        ).toJson();

        expect(firstJson[_workspaceKey], firstWorkspaceId.value);
        expect(secondJson[_workspaceKey], secondWorkspaceId.value);
        for (final String key in _taskKeysSharedWithArguments) {
          expect(firstJson[key], secondJson[key], reason: key);
        }
      }
    },
  );
}
