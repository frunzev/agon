import 'dart:math';

import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/fakes.dart';
import '../../../../support/random_inputs.dart';
import 'settings_screen_harness.dart';

Future<Workspace> pumpSettingsOnRandomWorkspace(
  WidgetTester tester,
  Random random,
) async {
  final AppDependencies dependencies = buildGalleryDependencies();
  final List<Workspace> workspaces = await createRandomWorkspaces(
    random,
    dependencies,
  );
  final Workspace chosen = pickOne(random, workspaces);
  await dependencies.workspaceRepository.switchWorkspace(chosen.id);

  await pumpSettingsScreen(
    tester,
    size: randomWindowSize(random),
    dependencies: dependencies,
  );
  return chosen;
}

Future<SettingsTab> pumpSettingsOnRandomTab(
  WidgetTester tester,
  Random random,
) async {
  await pumpSettingsScreen(
    tester,
    size: randomWindowSize(random),
    dependencies: buildGalleryDependencies(),
  );
  final SettingsTab tab = pickOne(random, SettingsTab.values);

  await selectSettingsTab(tester, tab);
  return tab;
}
