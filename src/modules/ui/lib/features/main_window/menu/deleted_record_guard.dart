import 'package:agent_orchestration/features/main_window/menu/route_records.dart';
import 'package:agent_orchestration/features/main_window/menu/route_screens.dart';
import 'package:agent_orchestration/features/main_window/windows/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/widgets.dart';

const String recordLoadingText = 'Loading…';

class DeletedRecordGuard extends StatelessWidget {
  const DeletedRecordGuard({
    required this.route,
    required this.dependencies,
    required this.navigation,
    required this.runWindowOpener,
    super.key,
  });

  final AppRoute route;
  final AppDependencies dependencies;
  final AppNavigation navigation;
  final RunWindowOpener? runWindowOpener;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        dependencies.taskRepository,
        dependencies.jobRepository,
        dependencies.projectRepository,
        dependencies.workflowRepository,
        dependencies.skillRepository,
        dependencies.ruleRepository,
        dependencies.runnerRepository,
        dependencies.deviceRepository,
      ]),
      builder: _showScreenWhileRecordExists,
      child: _isRecordMissing() ? null : _buildScreen(),
    );
  }

  Widget _showScreenWhileRecordExists(BuildContext context, Widget? screen) {
    if (_isRecordMissing()) {
      WidgetsBinding.instance.addPostFrameCallback(_closeMissingRecordPage);
      return const Center(child: Text(recordLoadingText));
    }
    return screen ?? _buildScreen();
  }

  bool _isRecordMissing() {
    return isRouteRecordMissing(route: route, dependencies: dependencies);
  }

  Widget _buildScreen() {
    return buildRouteScreen(
      route: route,
      dependencies: dependencies,
      navigation: navigation,
      runWindowOpener: runWindowOpener,
    );
  }

  void _closeMissingRecordPage(Duration _) {
    navigation.closeMissingRecordPage(route);
  }
}
