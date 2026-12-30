import 'dart:math';

import 'package:agent_orchestration/features/agents/shared/scope_text.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/rules/scope_rules.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_catalog_scopes.dart';

void main() {
  test('test_list_narrowest_places_property_projects_stand_for_their_'
      'workspace', () {
    final Random random = seededRandom(270271);

    for (int i = 0; i < propertyIterations; i += 1) {
      final (:ScopeCatalog catalog, :Scope scope) = randomCatalogScope(random);
      final Scope knownScope = catalog.keepKnownPlaces(scope);
      final List<String> places = listNarrowestPlaces(scope, catalog);
      final ProjectScope projects = knownScope.projects;

      if (projects is OnlyProjects && !listsNoPlace(knownScope)) {
        expect(places, projects.projects.map(catalog.nameOfProject));
      } else {
        expect(places, listLimitingPlaces(scope, catalog));
      }
    }
  });
}
