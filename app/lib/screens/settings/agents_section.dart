import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/agent_standing.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/joined_names.dart';
import 'package:agent_orchestration/presentation/login_computers.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/screens/settings/add_agent_dialog.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_dialog.dart';
import 'package:agent_orchestration/widgets/lists/list_group.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/status_label.dart';

const String addedAgentsLabel = 'Added';
const String notAddedAgentsLabel = 'Not added';
const String addAgentLabel = 'Add';
const String _logInOnceText = 'Log in once to use it';
const String _unknownStandingText = "No computer said if it's logged in";

class AgentsSection extends StatelessWidget {
  const AgentsSection({required this.dependencies, super.key});

  final AppDependencies dependencies;

  @override
  Widget build(BuildContext context) {
    final List<ListRowData> addedRows = <ListRowData>[];
    final List<ListRowData> otherRows = <ListRowData>[];
    for (final AgentKind agent in AgentKind.values) {
      final AgentStanding standing = findAgentStanding(
        agent: agent,
        runners: dependencies.runnerRepository.listRunners(),
      );
      if (standing == AgentStanding.added) {
        addedRows.add(_buildAddedRow(agent));
      } else {
        otherRows.add(_buildOtherRow(context, agent, standing));
      }
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        if (addedRows.isNotEmpty) _buildGroup(addedAgentsLabel, addedRows),
        if (otherRows.isNotEmpty) _buildGroup(notAddedAgentsLabel, otherRows),
      ],
    );
  }

  Widget _buildGroup(String label, List<ListRowData> rows) {
    return ListGroup(
      label: label,
      count: rows.length,
      list: ResponsiveList.plain(rows: rows),
    );
  }

  ListRowData _buildAddedRow(AgentKind agent) {
    final DeviceNames deviceNames = _readDeviceNames();
    final List<String> computerNames = <String>[
      for (final Runner runner in dependencies.runnerRepository.listRunners())
        if (runner.canRun(agent)) deviceNames.describeDevice(runner.deviceId),
    ];

    return ListRowData(
      key: ValueKey<AgentKind>(agent),
      lead: _buildLead(agent),
      main: ListRowMain(
        title: agent.label,
        subtitle: <TextSegment>[TextSegment('On ${joinNames(computerNames)}')],
      ),
      end: const StatusLabel(
        text: addedAgentsLabel,
        tone: StatusTone.normal,
        icon: AppIconKind.check,
      ),
    );
  }

  ListRowData _buildOtherRow(
    BuildContext context,
    AgentKind agent,
    AgentStanding standing,
  ) {
    return ListRowData(
      key: ValueKey<AgentKind>(agent),
      lead: _buildLead(agent),
      main: ListRowMain(
        title: agent.label,
        subtitle: <TextSegment>[
          TextSegment(
            standing == AgentStanding.unknown
                ? _unknownStandingText
                : _logInOnceText,
          ),
        ],
      ),
      end: AppButton.secondary(
        label: addAgentLabel,
        icon: AppIconKind.plus,
        onPressed: () => unawaited(_openAddDialog(context, agent)),
      ),
    );
  }

  Widget _buildLead(AgentKind agent) {
    return SizedBox(
      width: RowLead.width,
      child: Center(child: buildAgentMonogram(agent)),
    );
  }

  DeviceNames _readDeviceNames() {
    return DeviceNames(dependencies.deviceRepository.listDevices());
  }

  Future<void> _openAddDialog(BuildContext context, AgentKind agent) async {
    final List<LoginComputer> computers = listLoginComputers(
      agent: agent,
      runners: dependencies.runnerRepository.listRunners(),
      deviceNames: _readDeviceNames(),
      thisDeviceId: dependencies.deviceRepository.currentDevice().id,
      thisDeviceOffers: dependencies.runnerRepository.findThisDeviceOffers(),
    );

    await showAppDialog<void>(
      context: context,
      builder: (BuildContext _) => AddAgentDialog(
        agent: agent,
        computers: computers,
        repository: dependencies.agentLoginRepository,
      ),
    );
  }
}
