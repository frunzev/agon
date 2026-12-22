import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/shared/scope_selection.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_scope_catalogs.dart';
import 'random_scope_selections.dart';

typedef SelectionInCatalog = ({
  ScopeCatalog catalog,
  ScopeSelection selection,
});

typedef ToggledWorkspace = ({
  ScopeCatalog catalog,
  ScopeSelection selection,
  ScopeSelection changed,
});

SelectionInCatalog randomSelectionInCatalog(Random random) {
  final ScopeCatalog catalog = randomScopeCatalog(random);
  final ScopeSelection selection = randomSelectionIn(random, catalog);
  return (catalog: catalog, selection: selection);
}

ToggledWorkspace toggleRandomWorkspace(Random random) {
  final SelectionInCatalog scene = randomSelectionInCatalog(random);
  final WorkspaceId workspaceId = pickOne(
    random,
    listCatalogWorkspaceIds(scene.catalog),
  );
  final ScopeSelection changed = random.nextBool()
      ? scene.selection.withWorkspace(workspaceId, scene.catalog)
      : scene.selection.withoutWorkspace(workspaceId, scene.catalog);
  return (
    catalog: scene.catalog,
    selection: scene.selection,
    changed: changed,
  );
}
