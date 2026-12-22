import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/shared/scope_catalog_lookup.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';

abstract class ScopedLibraryScreen extends StatelessWidget {
  const ScopedLibraryScreen({
    required this.workspaceRepository,
    required this.projectRepository,
    required this.navigation,
    super.key,
  });

  final WorkspaceRepository workspaceRepository;
  final ProjectRepository projectRepository;
  final AppNavigation navigation;

  List<Listenable> get watchedRepositories;

  Widget buildPage(BuildContext context, ScopeCatalog catalog);

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        ...watchedRepositories,
        workspaceRepository,
        projectRepository,
      ]),
      builder: _buildPageWithCatalog,
    );
  }

  Widget _buildPageWithCatalog(BuildContext context, Widget? _) {
    final ScopeCatalog catalog = collectScopeCatalog(
      workspaceRepository: workspaceRepository,
      projectRepository: projectRepository,
    );

    return buildPage(context, catalog);
  }
}
