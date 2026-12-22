import 'dart:async';
import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_dialog.dart';

import '../../support/random_inputs.dart';
import '../../support/random_scope_catalogs.dart';
import '../../support/sample_scopes.dart';
import 'support/availability_scenes.dart';

const String _openLabel = 'Open';

final class _AskedAvailability {
  bool isAnswered = false;
  WorkspaceScope? answer;
}

Widget _buildAskingButton({
  required List<Workspace> workspaces,
  required _AskedAvailability asked,
}) {
  return Builder(
    builder: (BuildContext context) => TextButton(
      onPressed: () => unawaited(
        askWorkflowAvailability(
          context: context,
          workspaces: workspaces,
          availability: const AllWorkspaces(),
        ).then((WorkspaceScope? answer) {
          asked.isAnswered = true;
          asked.answer = answer;
        }),
      ),
      child: const Text(_openLabel),
    ),
  );
}

Future<_AskedAvailability> _openAskedDialog(
  WidgetTester tester,
  Random random, {
  required List<Workspace> workspaces,
}) async {
  final _AskedAvailability asked = _AskedAvailability();
  await pumpOnRandomWidth(
    tester,
    random,
    _buildAskingButton(workspaces: workspaces, asked: asked),
  );
  await tester.tap(find.text(_openLabel));
  await tester.pumpAndSettle();
  return asked;
}

void main() {
  test('test_workflow_availability_dialog_property_keeps_every_field', () {
    final Random random = seededRandom(150401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Workspace> workspaces = randomScopeCatalog(random).workspaces;
      final WorkspaceScope availability = randomWorkspaceScope(random);
      final Key key = ValueKey<int>(i);

      final WorkflowAvailabilityDialog dialog = WorkflowAvailabilityDialog(
        key: key,
        workspaces: workspaces,
        initialAvailability: availability,
      );

      expect(dialog.workspaces, same(workspaces));
      expect(dialog.initialAvailability, same(availability));
      expect(dialog.key, key);
    }
  });

  testWidgets('test_ask_workflow_availability_property_done_returns_the_'
      'chosen_workspaces', (WidgetTester tester) async {
    final Random random = seededRandom(150402);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScopeCatalog catalog = randomScopeCatalog(random);
      final List<Workspace> chosen = pickSomeWorkspaces(
        random,
        catalog.workspaces,
      );
      final _AskedAvailability asked = await _openAskedDialog(
        tester,
        random,
        workspaces: catalog.workspaces,
      );
      expect(find.text(availabilityDialogTitle), findsOneWidget);

      await chooseWorkspacesInDialog(tester, chosen);

      expect(asked.isAnswered, isTrue);
      expect(listAvailableIds(asked.answer!), <Object>[
        for (final Workspace workspace in chosen) workspace.id,
      ]);
      expect(find.text(availabilityDialogTitle), findsNothing);
    }
  });

  testWidgets('test_ask_workflow_availability_property_closing_returns_'
      'nothing', (WidgetTester tester) async {
    final Random random = seededRandom(150403);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScopeCatalog catalog = randomScopeCatalog(random);
      final _AskedAvailability asked = await _openAskedDialog(
        tester,
        random,
        workspaces: catalog.workspaces,
      );

      await tester.tapAt(dialogBarrierSpot);
      await tester.pumpAndSettle();

      expect(asked.isAnswered, isTrue);
      expect(asked.answer, isNull);
    }
  });
}
