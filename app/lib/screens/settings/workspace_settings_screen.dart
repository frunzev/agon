import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/background/runner_presence.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/data/rules/device_roles.dart';
import 'package:agent_orchestration/screens/settings.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:agent_orchestration/widgets/tab_strip.dart';

enum SettingsTab {
  server('Server'),
  commandsAndPushes('Commands and pushes'),
  protectedFiles('Protected files');

  SettingsTab(this.label);

  final String label;
}

class WorkspaceSettingsScreen extends StatefulWidget {
  const WorkspaceSettingsScreen({
    required this.workspaceRepository,
    required this.deviceRepository,
    required this.runnerPresence,
    super.key,
  });

  final WorkspaceRepository workspaceRepository;
  final DeviceRepository deviceRepository;
  final RunnerPresence? runnerPresence;

  @override
  State<WorkspaceSettingsScreen> createState() =>
      _WorkspaceSettingsScreenState();
}

class _WorkspaceSettingsScreenState extends State<WorkspaceSettingsScreen> {
  SettingsTab _selectedTab = SettingsTab.server;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        widget.workspaceRepository,
        widget.deviceRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final Workspace workspace = widget.workspaceRepository.currentWorkspace();
    final String workspaceName = workspace.name;
    final String? peerAddressProblem = widget.deviceRepository
        .findPeerAddressProblem();
    final RunnerPresence? startAtLoginPresence = _findStartAtLoginPresence();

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
        if (_selectedTab == SettingsTab.server && startAtLoginPresence != null)
          StartAtLoginSection(runnerPresence: startAtLoginPresence),
      ],
    );
  }

  RunnerPresence? _findStartAtLoginPresence() {
    final DeviceRole role = widget.deviceRepository.currentDevice().role;
    if (!roleRunsTasks(role)) {
      return null;
    }
    return widget.runnerPresence;
  }

  void _selectTab(int index) {
    setState(() => _selectedTab = SettingsTab.values[index]);
  }

  Widget _buildTab(Workspace workspace) {
    switch (_selectedTab) {
      case SettingsTab.server:
        return AppServerSection(
          workspaceRepository: widget.workspaceRepository,
          deviceRepository: widget.deviceRepository,
        );
      case SettingsTab.commandsAndPushes:
        return WorkspaceApprovalPolicySection(
          workspaceRepository: widget.workspaceRepository,
        );
      case SettingsTab.protectedFiles:
        return ProtectedFilesSection(
          key: ValueKey<WorkspaceId>(workspace.id),
          workspaceRepository: widget.workspaceRepository,
        );
    }
  }
}
