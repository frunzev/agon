import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/agon_commands.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/random_agent_choice_json.dart';
import '../support/random_catalog_json.dart';

void main() {
  test('test_agon_chat_commands_property_send_what_the_node_reads', () {
    final Random random = seededRandom(10065);
    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkspaceId workspaceId = WorkspaceId(randomText(random));
      final String message = randomText(random);
      const FindAgonChatCommand find = FindAgonChatCommand();
      final StartAgonChatCommand start = StartAgonChatCommand(
        workspaceId: workspaceId,
        message: message,
      );

      expect(find.arguments, isEmpty);
      expect(start.arguments, <String, Object?>{
        'workspace_id': workspaceId.value,
        'message': message,
      });
      expect(find.decodeReply(null), isNull);
      expect(start.decodeReply(null), isNull);
    }
  });

  test('test_agon_chat_view_property_survives_a_json_round_trip', () {
    final Random random = seededRandom(10066);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonChatView view = AgonChatView(
        workspaceId: WorkspaceId(randomText(random)),
        runId: RunId(randomText(random)),
        firstMessage: randomText(random),
        choice: randomAgentChoice(random),
        runsOn: decodeRunnerTarget(randomRunnerTargetJson(random)),
      );

      final AgonChatView copy = AgonChatView.fromJson(view.toJson());

      expect(copy.workspaceId, view.workspaceId);
      expect(copy.runId, view.runId);
      expect(copy.firstMessage, view.firstMessage);
      expect(copy.choice, view.choice);
      expect(copy.runsOn, view.runsOn);
    }
  });

  test('test_look_up_for_agon_command_property_passes_everything_on', () {
    final Random random = seededRandom(10067);
    for (int i = 0; i < propertyIterations; i += 1) {
      final AgonAction action = AgonAction(
        name: randomText(random),
        arguments: <String, Object?>{randomText(random): randomText(random)},
      );
      final LookUpForAgonCommand lookUp = LookUpForAgonCommand(action);
      final Object reply = <String>[randomText(random)];

      expect(lookUp.name, action.name);
      expect(lookUp.arguments, action.arguments);
      expect(lookUp.decodeReply(reply), same(reply));
    }
  });
}
