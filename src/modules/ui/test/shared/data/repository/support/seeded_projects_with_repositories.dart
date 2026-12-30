import 'dart:math';

import 'package:agent_orchestration/shared/data/models/project.dart';

import 'project_contract_rigs.dart';

typedef ProjectWithRepositories = ({
  ProjectContractWorld world,
  Project project,
});

Future<ProjectWithRepositories?> pickProjectWithRepositories(
  Random random,
) async {
  final ProjectContractWorld world = await buildProjectWorldAfterRandomSteps(
    random,
  );
  final Project? project = pickSeededProject(random, world);
  if (project == null || project.repositories.isEmpty) {
    closeProjectContractWorld(world);
    return null;
  }
  return (world: world, project: project);
}
