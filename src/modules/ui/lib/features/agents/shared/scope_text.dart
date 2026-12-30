import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/rules/scope_rules.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';

const String _everywhereLabel = 'Everywhere';
const String _nowhereLabel = 'Nowhere';
const String _allProjectsLabel = 'all projects';
const String _nameSeparator = ', ';
const String _partSeparator = ' · ';

List<String> _nameWorkspaces(WorkspaceScope workspaces, ScopeCatalog catalog) {
  switch (workspaces) {
    case AllWorkspaces():
      return const <String>[];
    case OnlyWorkspaces():
      return <String>[
        for (final WorkspaceId workspaceId in workspaces.workspaces)
          catalog.nameOfWorkspace(workspaceId),
      ];
  }
}

List<String> _nameProjects(ProjectScope projects, ScopeCatalog catalog) {
  switch (projects) {
    case AllProjects():
      return const <String>[];
    case OnlyProjects():
      return <String>[
        for (final ProjectId projectId in projects.projects)
          catalog.nameOfProject(projectId),
      ];
  }
}

List<String> listLimitingPlaces(Scope scope, ScopeCatalog catalog) {
  final Scope knownScope = catalog.keepKnownPlaces(scope);
  if (listsNoPlace(knownScope)) {
    return const <String>[_nowhereLabel];
  }

  return <String>[
    ..._nameWorkspaces(knownScope.workspaces, catalog),
    ..._nameProjects(knownScope.projects, catalog),
  ];
}

List<String> listNarrowestPlaces(Scope scope, ScopeCatalog catalog) {
  final Scope knownScope = catalog.keepKnownPlaces(scope);
  final List<String> projectNames = _nameProjects(
    knownScope.projects,
    catalog,
  );
  if (listsNoPlace(knownScope) || projectNames.isEmpty) {
    return listLimitingPlaces(scope, catalog);
  }
  return projectNames;
}

List<String> describeScopeChips(Scope scope, ScopeCatalog catalog) {
  final List<String> places = listLimitingPlaces(scope, catalog);
  if (places.isEmpty) {
    return const <String>[_everywhereLabel];
  }
  return places;
}

String describeScopeLine(Scope scope, ScopeCatalog catalog) {
  final Scope knownScope = catalog.keepKnownPlaces(scope);
  if (listsNoPlace(knownScope)) {
    return _nowhereLabel;
  }

  final List<String> workspaceNames = _nameWorkspaces(
    knownScope.workspaces,
    catalog,
  );
  final List<String> projectNames = _nameProjects(
    knownScope.projects,
    catalog,
  );
  final List<String> parts = <String>[];

  if (workspaceNames.isNotEmpty) {
    parts.add(workspaceNames.join(_nameSeparator));
  }
  if (projectNames.isNotEmpty) {
    parts.add(projectNames.join(_nameSeparator));
  } else if (workspaceNames.isNotEmpty) {
    parts.add(_allProjectsLabel);
  }

  if (parts.isEmpty) {
    return _everywhereLabel;
  }
  return parts.join(_partSeparator);
}
