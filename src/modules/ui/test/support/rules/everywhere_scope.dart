import 'package:agent_orchestration/shared/data/models/scope.dart';

const Scope everywhereScope = Scope(
  workspaces: AllWorkspaces(),
  projects: AllProjects(),
);
