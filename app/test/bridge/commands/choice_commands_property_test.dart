import 'dart:math';

import 'package:agent_orchestration/bridge/commands/agon_commands.dart';
import 'package:agent_orchestration/bridge/commands/run_commands.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../support/random_typed_values.dart';

void main() {
  test('test_arguments_property_absent_choices_are_left_out', () {
    final Random random = seededRandom(91041);
    for (int i = 0; i < propertyIterations; i += 1) {
      final SendChatMessageCommand message = SendChatMessageCommand(
        workspaceId: randomWorkspaceId(random),
        runId: randomRunId(random),
        text: randomText(random),
      );
      final StartAgonChatCommand start = StartAgonChatCommand(
        workspaceId: randomWorkspaceId(random),
        message: randomText(random),
      );

      expect(message.arguments.keys, <String>[
        'workspace_id',
        'run_id',
        'text',
      ]);
      expect(start.arguments.keys, <String>['workspace_id', 'message']);
    }
  });
}
