import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/refused_action_properties.dart';
import 'opened_workspace_approvals.dart';
import 'pairing_approval_steps.dart';

const String _approveLabel = 'Approve';

void main() {
  testWidgets('test_add_workspace_property_each_workspace_is_added_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(104907);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
        tester,
        random,
      );
      final String added = pickOne(
        random,
        listWorkspaceNames(opened.workspaces),
      );

      final int repeatCount = 1 + random.nextInt(3);
      for (int repeat = 0; repeat < repeatCount; repeat += 1) {
        await addFieldTag(tester, label: workspacesLabel, tag: added);
      }

      final List<String> shown = readShownTags(tester);
      expect(shown.where((String name) => name == added), hasLength(1));
      expect(shown.toSet(), hasLength(shown.length));
    }
  });

  testWidgets('test_add_workspace_property_approval_sends_the_chosen_ids', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(104908);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ChangedApproval changed = await changeChosenOfRandomWorkspaces(
        tester,
        random,
      );
      if (changed.chosen.isEmpty) {
        continue;
      }

      await tapButtonLabelled(tester, _approveLabel);

      expect(
        changed.opened.page.pairing.approvedWorkspaces.single,
        <WorkspaceId>[
          for (final String name in changed.chosen)
            findWorkspaceId(changed.opened.workspaces, name),
        ],
      );
    }
  });

  testWidgets('test_add_workspace_property_names_outside_the_list_are_'
      'ignored', (WidgetTester tester) async {
    final Random random = seededRandom(104909);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
        tester,
        random,
      );

      await addFieldTag(
        tester,
        label: workspacesLabel,
        tag: 'missing ${randomText(random)}',
      );

      expect(readShownTags(tester), <String>[opened.workspaces.first.name]);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_remove_workspace_property_removes_only_that_one', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(104910);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
        tester,
        random,
      );
      await chooseEveryWorkspace(tester, opened.workspaces);
      final String removed = pickOne(
        random,
        listWorkspaceNames(opened.workspaces),
      );

      await removeWorkspaceTag(tester, removed);

      expect(readShownTags(tester), <String>[
        for (final String name in listWorkspaceNames(opened.workspaces))
          if (name != removed) name,
      ]);
    }
  });

  testWidgets('test_remove_workspace_property_removed_workspaces_are_not_'
      'approved', (WidgetTester tester) async {
    final Random random = seededRandom(104911);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
        tester,
        random,
      );
      final String kept = pickOne(
        random,
        listWorkspaceNames(opened.workspaces),
      );
      await addFieldTag(tester, label: workspacesLabel, tag: kept);
      if (kept != opened.workspaces.first.name) {
        await removeWorkspaceTag(tester, opened.workspaces.first.name);
      }

      await tapButtonLabelled(tester, _approveLabel);

      expect(opened.page.pairing.approvedWorkspaces.single, <WorkspaceId>[
        findWorkspaceId(opened.workspaces, kept),
      ]);
    }
  });

  testWidgets('test_remove_workspace_property_removing_all_blocks_'
      'approval', (WidgetTester tester) async {
    final Random random = seededRandom(104912);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
        tester,
        random,
      );

      await removeWorkspaceTag(tester, opened.workspaces.first.name);
      await tapButtonLabelled(tester, _approveLabel);

      expect(readShownTags(tester), isEmpty);
      expect(opened.page.pairing.approvedWorkspaces, isEmpty);
      expect(opened.page.pairing.findPendingRequest(), isNotNull);
    }
  });
}
