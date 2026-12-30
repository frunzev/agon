import 'dart:math';

import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_scope_catalogs.dart';

ScopeCatalog shuffleCatalog(Random random, ScopeCatalog catalog) {
  final List<Workspace> workspaces = List<Workspace>.of(catalog.workspaces);
  final List<Project> projects = List<Project>.of(catalog.projects);
  workspaces.shuffle(random);
  projects.shuffle(random);

  return ScopeCatalog(workspaces: workspaces, projects: projects);
}

typedef CatalogFromCopies = ({
  List<Workspace> workspaces,
  List<Project> projects,
  ScopeCatalog catalog,
});

typedef CatalogWorkspace = ({ScopeCatalog catalog, Workspace workspace});

typedef ShuffledCatalogWorkspace = ({
  ScopeCatalog catalog,
  ScopeCatalog shuffled,
  Workspace workspace,
});

CatalogFromCopies buildCatalogFromCopies(Random random) {
  final ScopeCatalog source = randomScopeCatalog(random);
  final List<Workspace> workspaces = List<Workspace>.of(source.workspaces);
  final List<Project> projects = List<Project>.of(source.projects);
  final ScopeCatalog catalog = ScopeCatalog(
    workspaces: workspaces,
    projects: projects,
  );
  return (workspaces: workspaces, projects: projects, catalog: catalog);
}

CatalogWorkspace pickCatalogWorkspace(Random random) {
  final ScopeCatalog catalog = randomScopeCatalog(random);
  final Workspace workspace = pickOne(random, catalog.workspaces);
  return (catalog: catalog, workspace: workspace);
}

ShuffledCatalogWorkspace pickShuffledCatalogWorkspace(Random random) {
  final ScopeCatalog catalog = randomScopeCatalog(random);
  final ScopeCatalog shuffled = shuffleCatalog(random, catalog);
  final Workspace workspace = pickOne(random, catalog.workspaces);
  return (catalog: catalog, shuffled: shuffled, workspace: workspace);
}
