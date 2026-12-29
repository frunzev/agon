import 'catalog_repository_rigs.dart';
import 'project_reply_race.dart';

Future<List<String>> reloadProjectRig(ProjectRig rig) {
  return reloadProjectsFrom(rig.node.channel, rig.workspaces);
}

List<String> describeShownProjects(ProjectRig rig) {
  return describeSortedProjects(
    listEveryProject(rig.projects, rig.workspaces),
  );
}
