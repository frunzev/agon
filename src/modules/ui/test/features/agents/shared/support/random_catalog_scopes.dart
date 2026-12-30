import 'dart:math';

import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';

import '../../../../support/random_scope_catalogs.dart';

typedef CatalogScope = ({ScopeCatalog catalog, Scope scope});

CatalogScope randomCatalogScope(Random random) {
  final ScopeCatalog catalog = randomScopeCatalog(random);
  final Scope scope = randomScopeInCatalog(random, catalog);
  return (catalog: catalog, scope: scope);
}
