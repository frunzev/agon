import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agents_section.dart';
import 'package:agent_orchestration/features/devices/keep_backup/app_server_section.dart';
import 'package:agent_orchestration/features/projects/hide_files/protected_files_section.dart';
import 'package:agent_orchestration/features/tasks/approve_request/workspace_approval_policy_section.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/tab_strip.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/app_harness.dart';
import '../../../../support/form_finders.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/widget_harness.dart';

const String settingsTitle = 'Settings';
const SectionRoute settingsRoute = SectionRoute(AppSection.settings);
const double _shortestWindowHeight = 600;
const double _tallestWindowHeight = 1100;
const int _mostCreatedWorkspaces = 4;

Size randomWindowSize(Random random) {
  return Size(
    randomWidth(random, least: narrowestWidth, most: widestWidth),
    randomWidth(
      random,
      least: _shortestWindowHeight,
      most: _tallestWindowHeight,
    ),
  );
}

Finder findInSettingsScreen(Finder matching) {
  return find.descendant(
    of: find.byType(WorkspaceSettingsScreen),
    matching: matching,
  );
}

String describeWorkspaceSummary(String workspaceName) {
  return 'For the $workspaceName workspace.';
}

Future<List<Workspace>> createRandomWorkspaces(
  Random random,
  AppDependencies dependencies,
) async {
  final int createdCount = random.nextInt(_mostCreatedWorkspaces);
  for (int i = 0; i < createdCount; i += 1) {
    await dependencies.workspaceRepository.createWorkspace(
      name: 'team-${random.nextInt(1000)}-$i',
    );
  }
  return dependencies.workspaceRepository.listWorkspaces();
}

Future<AppNavigation> pumpSettingsScreen(
  WidgetTester tester, {
  required Size size,
  required AppDependencies dependencies,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  return await pumpApp(
    tester,
    size: size,
    route: settingsRoute,
    dependencies: dependencies,
  );
}

Future<void> selectSettingsTab(WidgetTester tester, SettingsTab tab) async {
  final Finder label = find.descendant(
    of: find.byType(TabStrip),
    matching: find.text(tab.label),
  );
  await tapVisible(tester, label);
  await pumpFrames(tester);
}

Type sectionTypeOfTab(SettingsTab tab) {
  switch (tab) {
    case SettingsTab.agents:
      return AgentsSection;
    case SettingsTab.server:
      return AppServerSection;
    case SettingsTab.commands:
      return WorkspaceApprovalPolicySection;
    case SettingsTab.hiddenFiles:
      return ProtectedFilesSection;
  }
}
