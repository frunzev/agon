import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/scope.dart';

List<Object?> describeScopeFields(Scope scope) {
  final List<Object?> workspaceFields = switch (scope.workspaces) {
    AllWorkspaces() => const <Object?>['all workspaces'],
    OnlyWorkspaces(:final List<WorkspaceId> workspaces) => <Object?>[
      'only workspaces',
      ...workspaces,
    ],
  };
  final List<Object?> projectFields = switch (scope.projects) {
    AllProjects() => const <Object?>['all projects'],
    OnlyProjects(:final List<ProjectId> projects) => <Object?>[
      'only projects',
      ...projects,
    ],
  };

  return <Object?>[...workspaceFields, ...projectFields];
}
