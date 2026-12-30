import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/lists/stacked_list_row.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/gallery/gallery_workspaces.dart';
import '../support/list_harness.dart';
import 'approvals_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';

const String _repositoryHost = 'github.com';

const List<StepDefinition<ApprovalsUiWorld>> repositoryAccessSteps =
    <StepDefinition<ApprovalsUiWorld>>[
      StepDefinition<ApprovalsUiWorld>(
        pattern: 'agents may push to {string} and only read {string}',
        handler: _allowPushingAndReading,
      ),
      StepDefinition<ApprovalsUiWorld>(
        pattern: 'the user opens the project of these repos',
        handler: _openProject,
      ),
      StepDefinition<ApprovalsUiWorld>(
        pattern: 'the page says {string} beside {string}',
        handler: _checkShownAccess,
      ),
    ];

Future<void> _allowPushingAndReading(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String pushedPath, String readPath] = captures.texts;
  allowInRepositories(world, <String, AgentAccess>{
    pushedPath: AgentAccess.pushAfterApproval,
    readPath: AgentAccess.readOnly,
  });
}

void allowInRepositories(
  ApprovalsUiWorld world,
  Map<String, AgentAccess> accessByPath,
) {
  world.app.windowSize = phoneSize;
  world.app.replaceDependencies(
    buildDependenciesWithRepositories(
      projectId: galleryProjects.first.id,
      repositories: <Repository>[
        for (final MapEntry<String, AgentAccess> allowed
            in accessByPath.entries)
          Repository(
            address: '$_repositoryHost/${allowed.key}',
            defaultBranch: 'main',
            agentAccess: allowed.value,
          ),
      ],
    ),
  );
}

Future<void> _openProject(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => openProjectOfRepositories(world);

Future<void> openProjectOfRepositories(ApprovalsUiWorld world) {
  return world.app.openApp(ProjectRoute(galleryProjects.first.id));
}

Future<void> _checkShownAccess(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String accessText, String path] = captures.texts;
  expect(findAccessBeside(path, accessText), findsOneWidget);
}

Finder findAccessBeside(String path, String accessText) {
  final Finder repositoryRow = find.ancestor(
    of: find.text(path),
    matching: find.byType(StackedListRow),
  );
  return find.descendant(of: repositoryRow, matching: find.text(accessText));
}
