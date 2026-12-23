import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:flutter_test/flutter_test.dart';

List<ProjectId>? listScopedProjects(Scope scope) {
  final ProjectScope projects = scope.projects;
  if (projects is OnlyProjects) {
    return projects.projects;
  }
  return null;
}

void expectProjectsLeftScopes({
  required List<Scope> before,
  required List<Scope> after,
  required Set<ProjectId> forgotten,
}) {
  expect(after, hasLength(before.length));
  for (int index = 0; index < before.length; index += 1) {
    final List<ProjectId>? projectsBefore = listScopedProjects(before[index]);
    final List<ProjectId>? projectsAfter = listScopedProjects(after[index]);
    if (projectsBefore == null) {
      expect(projectsAfter, isNull);
      continue;
    }
    expect(projectsAfter, <ProjectId>[
      for (final ProjectId projectId in projectsBefore)
        if (!forgotten.contains(projectId)) projectId,
    ]);
  }
}
