import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';

const String _taskField = 'task';
const String _workspaceIdField = 'workspace_id';

final class AgonWorkspaceOpening {
  const AgonWorkspaceOpening({
    required this.dependencies,
    required this.navigation,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;

  Future<void> openNamedBy(AgonAction action) {
    return _open(
      readField(action.arguments, _workspaceIdField, decodeWorkspaceId),
    );
  }

  Future<void> openForWorkOf(AgonAction action) async {
    final JsonObject place =
        readOptionalField(action.arguments, _taskField, decodeObject) ??
        action.arguments;
    final WorkspaceId? workspaceId = readOptionalField(
      place,
      _workspaceIdField,
      decodeWorkspaceId,
    );
    final WorkspaceId openWorkspaceId = dependencies.workspaceRepository
        .currentWorkspace()
        .id;
    if (workspaceId != null && workspaceId != openWorkspaceId) {
      await _open(workspaceId);
    }
  }

  Future<void> _open(WorkspaceId workspaceId) async {
    navigation.openSection(const SectionRoute(AppSection.projects));
    await dependencies.agonRepository.openWorkspace(workspaceId);
  }
}
