import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';
import 'package:agent_orchestration/screens/task_run/task_run_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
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
    super.key,
  });

  final AppNavigation navigation;
  final AppDependencies dependencies;
  final OnTopSwitch onTopSwitch;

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
    final TaskRunRoute route = navigation.currentRoute as TaskRunRoute;
    if (!_isRunKept(route)) {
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

    return TaskRunScreen.inOwnWindow(
      runId: route.runId,
      dependencies: dependencies,
      navigation: navigation,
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
