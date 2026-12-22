import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/screens/shared/scoped_library_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';

void expectScopedLibraryWiringKept(
  ScopedLibraryScreen screen, {
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  expect(screen.workspaceRepository, same(dependencies.workspaceRepository));
  expect(screen.projectRepository, same(dependencies.projectRepository));
  expect(screen.navigation, same(navigation));
}
