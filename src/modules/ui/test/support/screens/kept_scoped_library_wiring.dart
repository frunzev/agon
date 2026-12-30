import 'package:agent_orchestration/features/agents/shared/scoped_library_screen.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

void expectScopedLibraryWiringKept(
  ScopedLibraryScreen screen, {
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  expect(screen.workspaceRepository, same(dependencies.workspaceRepository));
  expect(screen.projectRepository, same(dependencies.projectRepository));
  expect(screen.navigation, same(navigation));
}
