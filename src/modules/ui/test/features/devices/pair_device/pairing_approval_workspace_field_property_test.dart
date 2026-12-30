import 'dart:math';

import 'package:agent_orchestration/features/devices/pair_device/tag_input_field.dart';
import 'package:agent_orchestration/features/devices/pair_device/tag_suggestions.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/refused_action_properties.dart';
import 'opened_workspace_approvals.dart';
import 'pairing_approval_steps.dart';

const String _noWorkspaceProblem = 'Choose at least one workspace';
const String _approveLabel = 'Approve';

void main() {
  testWidgets('test_build_workspace_catalog_property_suggests_every_'
      'workspace', (WidgetTester tester) async {
    final Random random = seededRandom(104901);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
        tester,
        random,
      );

      final TagInputField field = tester.widget(find.byType(TagInputField));
      expect(field.suggestions, listWorkspaceNames(opened.workspaces));
    }
  });

  testWidgets('test_build_workspace_catalog_property_follows_created_'
      'workspaces', (WidgetTester tester) async {
    final Random random = seededRandom(104902);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
        tester,
        random,
      );
      final String created = 'new-${random.nextInt(1000)}';

      await opened.page.dependencies.workspaceRepository.createWorkspace(
        name: created,
      );
      await pumpFrames(tester);
      await addFieldTag(tester, label: workspacesLabel, tag: created);

      expect(readShownTags(tester), <String>[
        opened.workspaces.first.name,
        created,
      ]);
    }
  });

  testWidgets('test_build_workspace_catalog_property_survives_a_deleted_'
      'chosen_workspace', (WidgetTester tester) async {
    final Random random = seededRandom(104903);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await deleteFirstChosenOfSpareWorkspaces(
        tester,
        random,
      );

      expect(tester.takeException(), isNull);
      expect(
        readShownTags(tester),
        isNot(contains(opened.workspaces.first.name)),
      );
    }
  });

  testWidgets('test_build_workspace_field_property_problem_only_after_'
      'approving_with_none', (WidgetTester tester) async {
    final Random random = seededRandom(104904);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
        tester,
        random,
      );

      await removeWorkspaceTag(tester, opened.workspaces.first.name);
      expect(find.text(_noWorkspaceProblem), findsNothing);
      await tapButtonLabelled(tester, _approveLabel);

      expect(find.text(_noWorkspaceProblem), findsOneWidget);
      expect(opened.page.pairing.calls, isEmpty);
      await addFieldTag(
        tester,
        label: workspacesLabel,
        tag: pickOne(random, listWorkspaceNames(opened.workspaces)),
      );
      expect(find.text(_noWorkspaceProblem), findsNothing);
    }
  });

  testWidgets('test_build_workspace_field_property_tags_show_names_in_'
      'chosen_order', (WidgetTester tester) async {
    final Random random = seededRandom(104905);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ChangedApproval changed = await changeChosenOfRandomWorkspaces(
        tester,
        random,
      );

      expect(readShownTags(tester), changed.chosen);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_build_workspace_field_property_fits_every_workspace_'
      'at_any_width', (WidgetTester tester) async {
    final Random random = seededRandom(104906);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalOfRandomWorkspaces(
        tester,
        random,
      );

      await chooseEveryWorkspace(tester, opened.workspaces);

      expect(readShownTags(tester), listWorkspaceNames(opened.workspaces));
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_list_chosen_workspace_ids_property_a_deleted_workspace_'
      'is_not_approved', (WidgetTester tester) async {
    final Random random = seededRandom(104916);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalWithSpareWorkspaces(
        tester,
        random,
      );
      final Workspace kept = opened.workspaces.last;
      await addFieldTag(tester, label: workspacesLabel, tag: kept.name);

      await deleteWorkspaceDuringApproval(
        tester,
        page: opened.page,
        workspaceId: opened.workspaces.first.id,
      );
      await tapButtonLabelled(tester, _approveLabel);

      expect(opened.page.pairing.approvedWorkspaces.single, <WorkspaceId>[
        kept.id,
      ]);
    }
  });

  testWidgets('test_list_chosen_workspace_ids_property_survivors_keep_'
      'their_order', (WidgetTester tester) async {
    final Random random = seededRandom(104917);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalWithSpareWorkspaces(
        tester,
        random,
      );
      final List<String> names = listWorkspaceNames(opened.workspaces);
      await chooseEveryWorkspace(tester, opened.workspaces);
      final Workspace deleted = pickOne(random, opened.workspaces);

      await deleteWorkspaceDuringApproval(
        tester,
        page: opened.page,
        workspaceId: deleted.id,
      );

      expect(readShownTags(tester), <String>[
        for (final String name in names)
          if (name != deleted.name) name,
      ]);
    }
  });

  testWidgets('test_list_chosen_workspace_ids_property_losing_every_chosen_'
      'workspace_blocks_approval', (WidgetTester tester) async {
    final Random random = seededRandom(104918);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await deleteFirstChosenOfSpareWorkspaces(
        tester,
        random,
      );
      await tapButtonLabelled(tester, _approveLabel);

      expect(find.text(_noWorkspaceProblem), findsOneWidget);
      expect(opened.page.pairing.approvedWorkspaces, isEmpty);
      expect(opened.page.pairing.findPendingRequest(), isNotNull);
    }
  });

  testWidgets('test_tag_suggestion_list_property_a_tapped_workspace_is_'
      'chosen', (WidgetTester tester) async {
    final Random random = seededRandom(104919);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedApproval opened = await openApprovalWithSpareWorkspaces(
        tester,
        random,
      );
      final String chosen = opened.workspaces.first.name;
      final String tapped = opened.workspaces.last.name;
      await enterFieldText(
        tester,
        label: workspacesLabel,
        text: random.nextBool() ? tapped : tapped.toUpperCase(),
      );

      await pumpFrames(tester);

      final Finder suggestion = find.descendant(
        of: find.byType(TagSuggestionList),
        matching: find.text(tapped),
      );
      await tester.ensureVisible(suggestion);
      await tester.tap(suggestion);
      await pumpFrames(tester);

      expect(readShownTags(tester), <String>[chosen, tapped]);
    }
  });
}
