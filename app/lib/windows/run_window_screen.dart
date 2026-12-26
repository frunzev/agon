import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/screens/task_run/task_run_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/project_route_screens.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/windows/keep_on_top_button.dart';
import 'package:agent_orchestration/windows/native_windows.dart';

const String _deletedRunTitle = 'This run was deleted';
const String _deletedRunMessage = 'Close this window to go on.';

class RunWindowScreen extends StatelessWidget {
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
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        navigation,
        dependencies.taskRepository,
      ]),
      builder: _buildShownPage,
    );
  }

  Widget _buildShownPage(BuildContext context, Widget? _) {
    final TaskRunRoute runRoute = navigation.routes.first as TaskRunRoute;
    if (!_isRunKept(runRoute)) {
      return const AppPage(
        children: <Widget>[
          EmptyState(
            title: _deletedRunTitle,
            message: _deletedRunMessage,
            action: null,
          ),
        ],
      );
    }

    final AppRoute shownRoute = navigation.currentRoute;
    if (shownRoute is ProjectFilesRoute) {
      return KeyedSubtree(
        key: ValueKey<AppRoute>(shownRoute),
        child: buildProjectFilesScreen(
          route: shownRoute,
          dependencies: dependencies,
          navigation: navigation,
        ),
      );
    }
    if (shownRoute is RepositoryFileRoute) {
      return KeyedSubtree(
        key: ValueKey<AppRoute>(shownRoute),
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
      onAgonChosen: onAgonChosen,
      windowActions: <Widget>[KeepOnTopButton(onTopSwitch: onTopSwitch)],
    );
  }

  bool _isRunKept(TaskRunRoute route) {
    try {
      dependencies.taskRepository.findRun(route.runId);
    } on RecordNotFound {
      return false;
    }
    return true;
  }
}
