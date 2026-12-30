import 'dart:math';

import 'package:agent_orchestration/features/workspaces/create_workspace/tab_strip.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../main_window/settings/support/settings_screen_harness.dart';

const List<String> _designTabLabels = <String>[
  'Agents',
  'Server',
  'Commands',
  'Hidden files',
];

void main() {
  testWidgets(
    'test_workspace_settings_screen_create_state_property_new_state',
    (WidgetTester tester) async {
      final AppDependencies dependencies = buildGalleryDependencies();
      final WorkspaceSettingsScreen screen = WorkspaceSettingsScreen(
        dependencies: dependencies,
      );

      final State<WorkspaceSettingsScreen> first = screen.createState();
      final State<WorkspaceSettingsScreen> second = screen.createState();

      expect(identical(first, second), isFalse);
      expect(first.mounted, isFalse);
    },
  );

  testWidgets(
    'test_workspace_settings_screen_create_state_property_tab_kept',
    (WidgetTester tester) async {
      final Random random = seededRandom(311042);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final AppDependencies dependencies = buildGalleryDependencies();
        await pumpSettingsScreen(
          tester,
          size: randomWindowSize(random),
          dependencies: dependencies,
        );
        final SettingsTab tab = pickOne(random, SettingsTab.values);
        await selectSettingsTab(tester, tab);

        await dependencies.workspaceRepository.createWorkspace(
          name: 'kept-$i',
        );
        await pumpFrames(tester);

        final TabStrip strip = tester.widget<TabStrip>(find.byType(TabStrip));
        expect(strip.selectedIndex, tab.index);
        expect(
          findInSettingsScreen(find.byType(sectionTypeOfTab(tab))),
          findsOne,
        );
      }
    },
  );

  testWidgets(
    'test_workspace_settings_screen_create_state_property_opens_agents',
    (WidgetTester tester) async {
      final Random random = seededRandom(311043);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        await pumpSettingsScreen(
          tester,
          size: randomWindowSize(random),
          dependencies: buildGalleryDependencies(),
        );

        final TabStrip strip = tester.widget<TabStrip>(find.byType(TabStrip));
        expect(strip.selectedIndex, SettingsTab.agents.index);
        expect(strip.labels, _designTabLabels);
      }
    },
  );

  testWidgets('test_workspace_settings_screen_build_property_no_overflow', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(311044);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Size size = randomWindowSize(random);
      await pumpSettingsScreen(
        tester,
        size: size,
        dependencies: buildGalleryDependencies(),
      );

      await selectSettingsTab(tester, pickOne(random, SettingsTab.values));

      expect(tester.takeException(), isNull, reason: 'size $size');
      expect(findInSettingsScreen(find.text(settingsTitle)), findsOne);
    }
  });

  testWidgets(
    'test_workspace_settings_screen_build_property_follows_a_switch',
    (WidgetTester tester) async {
      final Random random = seededRandom(311045);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final AppDependencies dependencies = buildGalleryDependencies();
        final List<Workspace> workspaces = await createRandomWorkspaces(
          random,
          dependencies,
        );
        await pumpSettingsScreen(
          tester,
          size: randomWindowSize(random),
          dependencies: dependencies,
        );
        final Workspace chosen = pickOne(random, workspaces);

        await dependencies.workspaceRepository.switchWorkspace(chosen.id);
        await pumpFrames(tester);

        final String summary = describeWorkspaceSummary(chosen.name);
        expect(findInSettingsScreen(find.text(summary)), findsOneWidget);
      }
    },
  );
}
