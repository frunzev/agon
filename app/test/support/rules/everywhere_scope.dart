import 'package:agent_orchestration/data/models/scope.dart';

const Scope everywhereScope = Scope(
  workspaces: AllWorkspaces(),
  projects: AllProjects(),
);
