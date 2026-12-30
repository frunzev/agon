import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';

const String _noChosenWorkspaceProblem = 'Choose one';

void requireChosenWorkspace(List<WorkspaceId> workspaces) {
  if (workspaces.isEmpty) {
    throw PeopleFacingRefusal(_noChosenWorkspaceProblem);
  }
}
