import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/devices/api.dart';
import 'package:agent_orchestration/features/main_window/api.dart';
import 'package:agent_orchestration/features/projects/api.dart';
import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/tab_strip.dart';
import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';

enum SettingsTab {
  agents('Agents'),
  server('Server'),
  commands('Commands'),
  hiddenFiles('Hidden files');

  SettingsTab(this.label);

  final String label;
}

class WorkspaceSettingsScreen extends StatefulWidget {
  const WorkspaceSettingsScreen({required this.dependencies, super.key});

  final AppDependencies dependencies;

  @override
  State<WorkspaceSettingsScreen> createState() =>
      _WorkspaceSettingsScreenState();
}

class _WorkspaceSettingsScreenState extends State<WorkspaceSettingsScreen> {
  SettingsTab _selectedTab = SettingsTab.agents;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        widget.dependencies.workspaceRepository,
        widget.dependencies.deviceRepository,
        widget.dependencies.runnerRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final Workspace workspace = widget.dependencies.workspaceRepository
        .currentWorkspace();
    final String workspaceName = workspace.name;
    final String? peerAddressProblem = widget.dependencies.deviceRepository
        .findPeerAddressProblem();
    final bool runsTasks = roleRunsTasks(
      widget.dependencies.deviceRepository.currentDevice().role,
    );
    final RunnerPresence? startAtLoginPresence = runsTasks
        ? widget.dependencies.runnerPresence
        : null;
    final DesktopGate? desktopGate = widget.dependencies.desktopGate;

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: 'Settings',
          summary: <TextSegment>[
            TextSegment('For the $workspaceName workspace.'),
          ],
        ),
        if (peerAddressProblem != null)
          PeerAddressBanner(problem: peerAddressProblem),
        TabStrip(
          labels: <String>[
            for (final SettingsTab tab in SettingsTab.values) tab.label,
          ],
          selectedIndex: _selectedTab.index,
          onSelected: _selectTab,
        ),
        _buildTab(workspace),
        if (_selectedTab == SettingsTab.agents && runsTasks)
          ComputerPermissionsSection(
            computerPermissionRepository:
                widget.dependencies.computerPermissionRepository,
          ),
        if (_selectedTab == SettingsTab.agents && desktopGate != null)
          ComputerControlSection(control: desktopGate.control),
        if (_selectedTab == SettingsTab.server)
          ConnectionsSection(
            runners: widget.dependencies.runnerRepository.listRunners(),
            networkReachRepository: widget.dependencies.networkReachRepository,
          ),
        if (_selectedTab == SettingsTab.server && startAtLoginPresence != null)
          StartAtLoginSection(runnerPresence: startAtLoginPresence),
        if (_selectedTab == SettingsTab.server)
          AppearanceSection(setting: widget.dependencies.appearanceSetting),
      ],
    );
  }

  void _selectTab(int index) {
    setState(() => _selectedTab = SettingsTab.values[index]);
  }

  Widget _buildTab(Workspace workspace) {
    switch (_selectedTab) {
      case SettingsTab.agents:
        return AgentsSection(dependencies: widget.dependencies);
      case SettingsTab.server:
        return AppServerSection(
          workspaceRepository: widget.dependencies.workspaceRepository,
          deviceRepository: widget.dependencies.deviceRepository,
          clock: widget.dependencies.clock,
        );
      case SettingsTab.commands:
        return WorkspaceApprovalPolicySection(
          workspaceRepository: widget.dependencies.workspaceRepository,
        );
      case SettingsTab.hiddenFiles:
        return ProtectedFilesSection(
          key: ValueKey<WorkspaceId>(workspace.id),
          workspaceRepository: widget.dependencies.workspaceRepository,
        );
    }
  }
}
