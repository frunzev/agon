import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/chosen_workspaces.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/sample_scopes.dart';

void main() {
  test('test_require_chosen_workspace_property_refuses_only_no_choice', () {
    final Random random = seededRandom(9303);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WorkspaceId> workspaces = pickSome(
        random,
        sampleWorkspaceIds,
      );

      if (workspaces.isEmpty) {
        expect(
          () => requireChosenWorkspace(workspaces),
          throwsA(
            isA<PeopleFacingRefusal>().having(
              (PeopleFacingRefusal refusal) => refusal.message,
              'message',
              'Choose one',
            ),
          ),
        );
      } else {
        requireChosenWorkspace(workspaces);
      }
    }
  });
}
