import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/node_backed/current_workspace_lookup.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shell/app_notice.dart';
import 'package:agent_orchestration/shell/app_route.dart';

final class ClosedNotices {
  ClosedNotices(this._dependencies);

  final AppDependencies _dependencies;
  final Map<String, AppRoute> _pageByCause = <String, AppRoute>{};

  bool contains(AppNotice notice) => _pageByCause.containsKey(notice.cause);

  void add(AppNotice notice) {
    _pageByCause[notice.cause] = notice.page;
  }

  void forgetEndedCauses(List<AppNotice> presentNotices) {
    final Set<String> presentCauses = <String>{
      for (final AppNotice notice in presentNotices) notice.cause,
    };
    _pageByCause.removeWhere(
      (String cause, AppRoute page) =>
          !presentCauses.contains(cause) && _isInSight(page),
    );
  }

  bool _isInSight(AppRoute page) {
    return page is! TaskRunRoute || _isRunInOpenWorkspace(page.runId);
  }

  bool _isRunInOpenWorkspace(RunId runId) {
    final WorkspaceId? openWorkspaceId = findCurrentWorkspaceId(
      _dependencies.workspaceRepository,
    );
    try {
      final Run run = _dependencies.taskRepository.findRun(runId);
      final Task task = _dependencies.taskRepository.findTask(run.taskId);
      final Project project = _dependencies.projectRepository.findProject(
        task.projectId,
      );
      return project.workspaceId == openWorkspaceId;
    } on RecordNotFound {
      return false;
    }
  }
}
