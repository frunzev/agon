import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/main_window/menu/bottom_tabs.dart';
import 'package:agent_orchestration/features/main_window/menu/route_pages.dart';
import 'package:agent_orchestration/features/main_window/menu/runner_status_routes.dart';
import 'package:agent_orchestration/features/main_window/menu/side_rail.dart';
import 'package:agent_orchestration/features/main_window/notices/api.dart';
import 'package:agent_orchestration/features/main_window/windows/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:flutter/material.dart';

const String accountLoadingText = 'Loading your account…';
const String outsideWorkspacesTitle = 'This device is in no workspace';

String describeAddingFromElsewhere(String deviceName) {
  return 'On another device, open Devices, press “Add a device” and choose '
      '$deviceName.';
}

class AppShell extends StatefulWidget {
  const AppShell({
    required this.dependencies,
    required this.navigation,
    required this.runWindowOpener,
    this.agonSession,
    super.key,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final RunWindowOpener? runWindowOpener;
  final AgonSession? agonSession;

  @override
  State<AppShell> createState() => _AppShellState();
}

class _AppShellState extends State<AppShell> {
  final GlobalKey<NavigatorState> _contentNavigatorKey =
      GlobalKey<NavigatorState>();
  late AgonSession _agonSession = _joinAgonSession();

  @override
  void didUpdateWidget(AppShell oldWidget) {
    super.didUpdateWidget(oldWidget);
    final bool isSameApp =
        oldWidget.dependencies == widget.dependencies &&
        oldWidget.navigation == widget.navigation;
    if (!isSameApp) {
      _leaveAgonSession(oldWidget);
      _agonSession = _joinAgonSession();
    }
  }

  @override
  void dispose() {
    _leaveAgonSession(widget);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final AppDependencies dependencies = widget.dependencies;

    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        widget.navigation,
        dependencies.approvalRepository,
        dependencies.personStepRepository,
        dependencies.unconfirmedWorkRepository,
        dependencies.workspaceRepository,
        dependencies.deviceRepository,
      ]),
      builder: _buildFrame,
    );
  }

  Widget _buildFrame(BuildContext context, Widget? _) {
    final AppDependencies dependencies = widget.dependencies;
    final bool isSettingUp = widget.navigation.currentRoute is SetupRoute;
    if (!isSettingUp && !_hasLoadedAccount(dependencies)) {
      return Scaffold(body: _describeMissingAccount());
    }

    if (isSettingUp) {
      final Widget setupContent = _buildContent(widget.navigation.routes);
      return Scaffold(body: SafeArea(child: setupContent));
    }

    final Device device = dependencies.deviceRepository.currentDevice();
    final List<AppRoute> shownRoutes = keepRunnerStatusAtRoot(
      routes: widget.navigation.routes,
      deviceId: device.id,
      role: device.role,
    );
    final Widget content = _buildContent(shownRoutes);
    if (roleShowsOnlyRunnerStatus(device.role)) {
      return Scaffold(body: SafeArea(child: content));
    }

    final AppSection currentSection = widget.navigation.currentRoute.section;
    final int pendingApprovalCount = dependencies.approvalRepository
        .listPendingApprovals()
        .length;
    final int openQuestionCount = dependencies.personStepRepository
        .listOpenPersonSteps()
        .length;
    final int unconfirmedCount = dependencies.unconfirmedWorkRepository
        .listUnconfirmed()
        .where((UnconfirmedItem item) => !item.isFinished)
        .length;
    final int pendingCount =
        pendingApprovalCount + openQuestionCount + unconfirmedCount;

    if (LayoutSize.of(context).isCompact) {
      return Scaffold(
        body: SafeArea(bottom: false, child: _hostAgon(content)),
        bottomNavigationBar: BottomTabs(
          currentSection: currentSection,
          pendingApprovalCount: pendingCount,
          onSectionSelected: _openSection,
        ),
      );
    }

    return Scaffold(
      backgroundColor: context.colors.ground,
      body: Row(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          SideRail(
            workspaceName: dependencies.workspaceRepository
                .currentWorkspace()
                .name,
            deviceName: device.name,
            currentSection: currentSection,
            pendingApprovalCount: pendingCount,
            onSectionSelected: _openSection,
            onWorkspacePressed: _openWorkspaceSwitcher,
          ),
          Expanded(child: SafeArea(left: false, child: _hostAgon(content))),
        ],
      ),
    );
  }

  AgonSession _joinAgonSession() {
    return widget.agonSession ??
        AgonSession(dependencies: widget.dependencies);
  }

  void _leaveAgonSession(AppShell shell) {
    if (shell.agonSession == null) {
      _agonSession.dispose();
    }
  }

  Widget _hostAgon(Widget content) {
    return AgonHost(
      key: ObjectKey(_agonSession),
      dependencies: widget.dependencies,
      navigation: widget.navigation,
      session: _agonSession,
      child: NoticeOverlay(
        dependencies: widget.dependencies,
        navigation: widget.navigation,
        child: content,
      ),
    );
  }

  Widget _buildContent(List<AppRoute> routes) {
    return NavigatorPopHandler<Object?>(
      onPopWithResult: _popContentPage,
      child: Navigator(
        key: _contentNavigatorKey,
        pages: buildRoutePages(
          routes: routes,
          dependencies: widget.dependencies,
          navigation: widget.navigation,
          runWindowOpener: widget.runWindowOpener,
        ),
        onDidRemovePage: _handleRemovedPage,
      ),
    );
  }

  Widget _describeMissingAccount() {
    final DeviceRepository devices = widget.dependencies.deviceRepository;
    final Device? device = devices.listDevices().isEmpty
        ? null
        : devices.currentDevice();
    if (device == null || device.workspaces.isNotEmpty) {
      return const Center(child: Text(accountLoadingText));
    }
    return AppPage(
      children: <Widget>[
        EmptyState(
          title: outsideWorkspacesTitle,
          message: describeAddingFromElsewhere(device.name),
          action: null,
        ),
      ],
    );
  }

  bool _hasLoadedAccount(AppDependencies dependencies) {
    final bool hasDevices = dependencies.deviceRepository
        .listDevices()
        .isNotEmpty;
    final bool hasWorkspaces = dependencies.workspaceRepository
        .listWorkspaces()
        .isNotEmpty;
    return hasDevices && hasWorkspaces;
  }

  void _openSection(AppSection section) {
    widget.navigation.openSection(SectionRoute(section));
  }

  void _openWorkspaceSwitcher() {
    widget.navigation.openRoute(const WorkspaceSwitcherRoute());
  }

  void _popContentPage(Object? _) {
    _contentNavigatorKey.currentState?.maybePop().ignore();
  }

  void _handleRemovedPage(Page<Object?> page) {
    if (widget.navigation.routes.length > 1) {
      widget.navigation.closeRoute();
    }
  }
}
