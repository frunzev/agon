import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:agent_orchestration/data/rules/naming.dart';
import 'package:agent_orchestration/data/rules/scope_rules.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/sample_records.dart';
import '../../support/sample_scopes.dart';

void main() {
  test('test_includes_workspace_property_all_or_listed', () {
    final Random random = seededRandom(9101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkspaceScope scope = randomWorkspaceScope(random);
      final WorkspaceId workspaceId = pickOne(random, sampleWorkspaceIds);
      final bool expected =
          scope is AllWorkspaces ||
          (scope as OnlyWorkspaces).workspaces.contains(workspaceId);

      expect(includesWorkspace(scope, workspaceId), expected);
    }
  });

  test('test_includes_project_property_all_or_listed', () {
    final Random random = seededRandom(9102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ProjectScope scope = randomProjectScope(random);
      final ProjectId projectId = pickOne(random, sampleProjectIds);
      final bool expected =
          scope is AllProjects ||
          (scope as OnlyProjects).projects.contains(projectId);

      expect(includesProject(scope, projectId), expected);
    }
  });

  test('test_does_scope_apply_property_needs_workspace_and_project', () {
    final Random random = seededRandom(9103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Scope scope = randomScope(random);
      final WorkspaceId workspaceId = pickOne(random, sampleWorkspaceIds);
      final ProjectId projectId = pickOne(random, sampleProjectIds);

      expect(
        doesScopeApply(
          scope: scope,
          workspaceId: workspaceId,
          projectId: projectId,
        ),
        includesWorkspace(scope.workspaces, workspaceId) &&
            includesProject(scope.projects, projectId),
      );
      expect(
        doesScopeApply(
          scope: const Scope.everywhere(),
          workspaceId: workspaceId,
          projectId: projectId,
        ),
        isTrue,
      );
    }
  });

  test('test_describe_name_problem_property_accepts_only_slugs', () {
    final Random random = seededRandom(9107);
    final RegExp slug = RegExp(r'^[a-z0-9-]{1,40}$');

    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = random.nextBool()
          ? randomText(random)
          : randomWordPhrase(random).toLowerCase().replaceAll(' ', '-');

      expect(describeNameProblem(name) == null, slug.hasMatch(name));
    }
  });
}
