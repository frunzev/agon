import 'package:agent_orchestration/features/main_window/menu/api.dart';
import 'package:agent_orchestration/features/main_window/windows/keep_on_top_button.dart';
import 'package:agent_orchestration/features/main_window/windows/native_windows.dart';
import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/node_backed/current_workspace_lookup.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:flutter/widgets.dart';

const EmptyState _deletedRun = EmptyState(
  title: 'This run was deleted',
  message: 'Close this window to go on.',
  action: null,
);
const EmptyState _runOfAnotherWorkspace = EmptyState(
  title: 'This run is in another workspace',
  message: 'Open that workspace again to go on.',
  action: null,
);

class RunWindowScreen extends StatefulWidget {
  const RunWindowScreen({
    required this.navigation,
    required this.dependencies,
    required this.onTopSwitch,
    required this.onAgonChosen,
    super.key,
  });

  final AppNavigation navigation;
  final AppDependencies dependencies;
  final OnTopSwitch onTopSwitch;
  final VoidCallback onAgonChosen;

  @override
  State<RunWindowScreen> createState() => _RunWindowScreenState();
}

class _RunWindowScreenState extends State<RunWindowScreen> {
  late final WorkspaceId? _runWorkspaceId;

  @override
  void initState() {
    super.initState();
    _runWorkspaceId = _findOpenWorkspaceId();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        widget.navigation,
        widget.dependencies.taskRepository,
        widget.dependencies.jobRepository,
      ]),
      builder: _buildShownPage,
    );
  }

  Widget _buildShownPage(BuildContext context, Widget? _) {
    final AppNavigation navigation = widget.navigation;
    final AppDependencies dependencies = widget.dependencies;
    final TaskRunRoute runRoute = navigation.routes.first as TaskRunRoute;
    final bool isRunMissing = isRouteRecordMissing(
      route: runRoute,
      dependencies: dependencies,
    );
    if (isRunMissing) {
      final bool isInOpenWorkspace = _findOpenWorkspaceId() == _runWorkspaceId;
      return AppPage(
        children: <Widget>[
          if (isInOpenWorkspace) _deletedRun else _runOfAnotherWorkspace,
        ],
      );
    }

    final AppRoute shownRoute = navigation.currentRoute;
    if (shownRoute is ProjectFilesRoute) {
      return KeyedSubtree(
        key: shownRoute.pageKey,
        child: buildProjectFilesScreen(
          route: shownRoute,
          dependencies: dependencies,
          navigation: navigation,
        ),
      );
    }
    if (shownRoute is RepositoryFileRoute) {
      return KeyedSubtree(
        key: shownRoute.pageKey,
        child: buildRepositoryFileScreen(
          route: shownRoute,
          dependencies: dependencies,
          navigation: navigation,
        ),
      );
    }
    return TaskRunScreen.inOwnWindow(
      runId: runRoute.runId,
      dependencies: dependencies,
      navigation: navigation,
      onAgonChosen: widget.onAgonChosen,
      windowActions: <Widget>[
        KeepOnTopButton(onTopSwitch: widget.onTopSwitch),
      ],
    );
  }

  WorkspaceId? _findOpenWorkspaceId() {
    return findCurrentWorkspaceId(widget.dependencies.workspaceRepository);
  }
}
