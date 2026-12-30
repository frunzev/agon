import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/protected_files_section_harness.dart';
import '../features/main_window/settings/support/settings_screen_harness.dart';
import 'main_agent_ui_world.dart';

final class HiddenFilesUiWorld {
  HiddenFilesUiWorld({required WidgetTester tester})
    : app = MainAgentUiWorld(tester: tester);

  final MainAgentUiWorld app;
  List<String> patternsBeforeAdding = const <String>[];

  WidgetTester get tester => app.tester;

  WorkspaceRepository get _repository => app.dependencies.workspaceRepository;

  List<String> get savedPatterns => readSavedPatterns(_repository);

  Future<void> openHiddenFiles() async {
    await app.openApp(const SectionRoute(AppSection.settings));
    await selectSettingsTab(tester, SettingsTab.hiddenFiles);
  }

  Future<void> addPattern(String pattern) async {
    patternsBeforeAdding = savedPatterns;
    await typeAndAddPattern(tester, pattern);
  }

  Future<void> removePattern(String pattern) async {
    final int position = savedPatterns.indexOf(pattern);
    await tapPatternButton(tester, findRemoveButtons().at(position));
  }

  Future<void> hidePattern(String pattern) async {
    final Workspace workspace = _repository.currentWorkspace();
    await _repository.saveProtectedFiles(
      workspaceId: workspace.id,
      patterns: <String>[...workspace.protectedFiles, pattern],
    );
  }

  Finder findPattern(String pattern) {
    return findInProtectedFiles(find.text(pattern));
  }
}
