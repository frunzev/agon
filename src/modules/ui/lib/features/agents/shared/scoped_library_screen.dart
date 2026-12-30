import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/parts/scope_catalog_lookup.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:flutter/widgets.dart';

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
