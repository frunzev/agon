import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/workflows/workflow_availability_link.dart';
import 'package:agent_orchestration/screens/workflows/workflow_text.dart';

import '../../support/random_inputs.dart';
import '../../support/random_scope_catalogs.dart';
import '../../support/sample_scopes.dart';
import 'support/availability_scenes.dart';

void main() {
  test('test_workflow_availability_link_property_keeps_every_field', () {
    final Random random = seededRandom(150601);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Workspace> workspaces = randomScopeCatalog(random).workspaces;
      final WorkspaceScope availability = randomWorkspaceScope(random);
      final List<WorkspaceScope> changes = <WorkspaceScope>[];
      final Key key = ValueKey<int>(i);

      final WorkflowAvailabilityLink link = WorkflowAvailabilityLink(
        key: key,
        workspaces: workspaces,
        availability: availability,
        onChanged: changes.add,
      );

      expect(link.workspaces, same(workspaces));
      expect(link.availability, same(availability));
      expect(link.key, key);
      link.onChanged(availability);
      expect(changes.single, same(availability));
    }
  });

  testWidgets('test_workflow_availability_link_property_reports_the_'
      'workspaces_chosen_in_its_dialog', (WidgetTester tester) async {
    final Random random = seededRandom(150602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScopeCatalog catalog = randomScopeCatalog(random);
      final List<Workspace> chosen = pickSomeWorkspaces(
        random,
        catalog.workspaces,
      );
      final List<WorkspaceScope> changes = <WorkspaceScope>[];
      await pumpOnRandomWidth(
        tester,
        random,
        WorkflowAvailabilityLink(
          workspaces: catalog.workspaces,
          availability: const AllWorkspaces(),
          onChanged: changes.add,
        ),
      );

      await tester.tap(find.textContaining(availableInPrefix));
      await tester.pumpAndSettle();
      await chooseWorkspacesInDialog(tester, chosen);

      expect(changes, hasLength(1));
      expect(listAvailableIds(changes.single), <Object>[
        for (final Workspace workspace in chosen) workspace.id,
      ]);
    }
  });

  testWidgets('test_workflow_availability_link_property_closing_the_'
      'dialog_reports_nothing', (WidgetTester tester) async {
    final Random random = seededRandom(150603);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScopeCatalog catalog = randomScopeCatalog(random);
      final List<WorkspaceScope> changes = <WorkspaceScope>[];
      await pumpOnRandomWidth(
        tester,
        random,
        WorkflowAvailabilityLink(
          workspaces: catalog.workspaces,
          availability: randomWorkspaceScope(random),
          onChanged: changes.add,
        ),
      );

      await tester.tap(find.textContaining(availableInPrefix));
      await tester.pumpAndSettle();
      await tester.tapAt(dialogBarrierSpot);
      await tester.pumpAndSettle();

      expect(changes, isEmpty);
    }
  });

  testWidgets('test_workflow_availability_link_property_names_where_the_'
      'workflow_is_available', (WidgetTester tester) async {
    final Random random = seededRandom(150604);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScopeCatalog catalog = randomScopeCatalog(random);
      final WorkspaceScope availability = randomWorkspaceScope(random);
      await pumpOnRandomWidth(
        tester,
        random,
        WorkflowAvailabilityLink(
          workspaces: catalog.workspaces,
          availability: availability,
          onChanged: (WorkspaceScope _) {},
        ),
      );

      final String places = describeAvailability(
        availability,
        catalog.workspaces,
      );
      expect(find.text('$availableInPrefix$places'), findsOneWidget);
      expect(tester.takeException(), isNull);
    }
  });
}
