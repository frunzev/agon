import 'dart:async';

import 'package:agent_orchestration/features/agents/connect_agent/add_agent_dialog.dart';
import 'package:agent_orchestration/features/agents/connect_agent/login_computers.dart';
import 'package:agent_orchestration/features/agents/connect_agent/remove_subscription_dialog.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/agent_standing.dart';
import 'package:agent_orchestration/shared/data/rules/device_runners.dart';
import 'package:agent_orchestration/shared/data/rules/known_subscriptions.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/joined_names.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_group.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_actions.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';

const String addedAgentsLabel = 'Added';
const String notAddedAgentsLabel = 'Not added';
const String addAgentLabel = 'Add';
const String _logInOnceText = 'Log in once to use it';
const String _oneMoreText = 'Log in with one more subscription';
const String _unknownStandingText = "No computer said if it's logged in";

bool _mayBeLoggedIn(AgentLoginState state) {
  return state == AgentLoginState.loggedIn || state == AgentLoginState.unknown;
}

String describeAnotherAgent(AgentKind agent) => 'Another ${agent.label}';

class AgentsSection extends StatelessWidget {
  const AgentsSection({required this.dependencies, super.key});

  final AppDependencies dependencies;

  @override
  Widget build(BuildContext context) {
    final List<Runner> runners = dependencies.runnerRepository.listRunners();
    final List<ListRowData> addedRows = <ListRowData>[];
    final List<ListRowData> otherRows = <ListRowData>[];
    for (final AgentKind agent in offeredAgents) {
      final List<AgentSubscription> subscriptions = listKnownSubscriptions(
        agent,
        runners,
      );
      for (final AgentSubscription subscription in subscriptions) {
        final AgentStanding standing = findAgentStanding(
          subscription: subscription,
          runners: runners,
        );
        if (standing == AgentStanding.added) {
          addedRows.add(_buildAddedRow(context, subscription));
        } else {
          otherRows.add(_buildOtherRow(context, subscription, standing));
        }
        if (standing == AgentStanding.added && subscription.isFirst) {
          otherRows.add(_buildAnotherRow(context, agent));
        }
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

  ListRowData _buildAddedRow(
    BuildContext context,
    AgentSubscription subscription,
  ) {
    return _buildRow(
      context,
      subscription: subscription,
      subtitle: 'On ${_nameLoggedInComputers(subscription)}',
      end: _buildRemoveButton(context, subscription),
    );
  }

  String _nameComputersOf(AgentSubscription subscription) {
    final DeviceNames deviceNames = _readDeviceNames();
    return joinNames(<String>[
      for (final Runner runner in _listHolders(subscription))
        deviceNames.describeDevice(runner.deviceId),
    ]);
  }

  String _nameLoggedInComputers(AgentSubscription subscription) {
    final DeviceNames deviceNames = _readDeviceNames();
    return joinNames(<String>[
      for (final Runner runner in dependencies.runnerRepository.listRunners())
        if (runner.canRun(subscription))
          deviceNames.describeDevice(runner.deviceId),
    ]);
  }

  List<Runner> _listHolders(AgentSubscription subscription) {
    return <Runner>[
      for (final Runner runner in dependencies.runnerRepository.listRunners())
        if (_listPlaces(runner, subscription).isNotEmpty) runner,
    ];
  }

  List<AgentPlace> _listPlaces(Runner runner, AgentSubscription subscription) {
    return <AgentPlace>[
      for (final RunnerAgent reported in runner.agents)
        if (reported.subscription == subscription &&
            (!subscription.isFirst || _mayBeLoggedIn(reported.state)))
          reported.place,
    ];
  }

  ListRowData _buildOtherRow(
    BuildContext context,
    AgentSubscription subscription,
    AgentStanding standing,
  ) {
    return _buildRow(
      context,
      subscription: subscription,
      subtitle: standing == AgentStanding.unknown
          ? _unknownStandingText
          : _logInOnceText,
      end: RowActions(
        actions: <Widget>[
          if (_listHolders(subscription).isNotEmpty)
            _buildRemoveButton(context, subscription),
          _buildAddButton(context, subscription),
        ],
      ),
    );
  }

  ListRowData _buildRow(
    BuildContext context, {
    required AgentSubscription subscription,
    required String subtitle,
    required Widget end,
  }) {
    return ListRowData(
      key: ValueKey<AgentSubscription>(subscription),
      lead: _buildLead(context, subscription.agent),
      main: ListRowMain(
        title: subscription.label,
        subtitle: <TextSegment>[TextSegment(subtitle)],
      ),
      end: end,
    );
  }

  ListRowData _buildAnotherRow(BuildContext context, AgentKind agent) {
    final AgentSubscription next = findNextSubscription(
      agent: agent,
      taken: _listTakenSubscriptions(agent),
    );

    return ListRowData(
      key: ValueKey<AgentKind>(agent),
      lead: _buildLead(context, agent),
      main: ListRowMain(
        title: describeAnotherAgent(agent),
        subtitle: const <TextSegment>[TextSegment(_oneMoreText)],
      ),
      end: _buildAddButton(context, next),
    );
  }

  List<AgentSubscription> _listTakenSubscriptions(AgentKind agent) {
    final AgentLoginStatus? status = dependencies.agentLoginRepository
        .findStatus();
    return <AgentSubscription>[
      ...listKnownSubscriptions(
        agent,
        dependencies.runnerRepository.listRunners(),
      ),
      if (status != null)
        for (final AgentPlace place in AgentPlace.values)
          for (final RunnerAgent extra in status.listExtraLogins(place))
            extra.subscription,
    ];
  }

  Widget _buildAddButton(BuildContext context, AgentSubscription added) {
    return AppButton.secondary(
      label: addAgentLabel,
      icon: AppIconKind.plus,
      onPressed: () => unawaited(_openAddDialog(context, added)),
    );
  }

  Widget _buildRemoveButton(BuildContext context, AgentSubscription removed) {
    return AppButton.secondary(
      label: removeSubscriptionLabel,
      onPressed: () => unawaited(_reviewRemoval(context, removed)),
    );
  }

  List<AgentPlace> _listPlacesHere(AgentSubscription subscription) {
    final Runner? thisRunner = findDeviceRunner(
      runners: dependencies.runnerRepository.listRunners(),
      deviceId: dependencies.deviceRepository.currentDevice().id,
    );
    if (thisRunner == null) {
      return const <AgentPlace>[];
    }
    return _listPlaces(thisRunner, subscription);
  }

  Widget _buildLead(BuildContext context, AgentKind agent) {
    return DefaultTextStyle.merge(
      style: TextStyle(color: context.colors.inkMuted),
      child: SizedBox(
        width: RowLead.width,
        child: Center(child: buildAgentMonogram(agent)),
      ),
    );
  }

  DeviceNames _readDeviceNames() {
    return DeviceNames(dependencies.deviceRepository.listDevices());
  }

  Future<void> _openAddDialog(
    BuildContext context,
    AgentSubscription subscription,
  ) async {
    final List<LoginComputer> computers = listLoginComputers(
      subscription: subscription,
      runners: dependencies.runnerRepository.listRunners(),
      deviceNames: _readDeviceNames(),
      thisDeviceId: dependencies.deviceRepository.currentDevice().id,
      thisDeviceOffers: dependencies.runnerRepository.findThisDeviceOffers(),
    );

    await showAppDialog<void>(
      context: context,
      builder: (BuildContext _) => AddAgentDialog(
        subscription: subscription,
        computers: computers,
        repository: dependencies.agentLoginRepository,
      ),
    );
  }

  Future<void> _reviewRemoval(
    BuildContext context,
    AgentSubscription subscription,
  ) async {
    final BuildContext rootContext = Navigator.of(
      context,
      rootNavigator: true,
    ).context;
    final List<AgentPlace> places = _listPlacesHere(subscription);
    final RemovalChoice? choice = await showAppDialog<RemovalChoice>(
      context: context,
      builder: (BuildContext _) => RemoveSubscriptionDialog(
        subscription: subscription,
        otherComputers: places.isEmpty ? _nameComputersOf(subscription) : null,
      ),
    );
    if (choice != RemovalChoice.remove || !rootContext.mounted) {
      return;
    }

    bool mayStayValid = false;
    await runShowingRefusal(
      context: rootContext,
      title: describeRemovalTitle(subscription),
      actionLabel: removeSubscriptionLabel,
      action: () async {
        for (final AgentPlace place in places) {
          final RemovedLogin removedLogin = await dependencies
              .agentLoginRepository
              .removeSubscription(subscription, place);
          if (removedLogin == RemovedLogin.mayStayValid) {
            mayStayValid = true;
          }
        }
      },
    );
    if (mayStayValid && rootContext.mounted) {
      await showAppDialog<void>(
        context: rootContext,
        builder: (BuildContext _) =>
            LeftLoginDialog(subscription: subscription),
      );
    }
  }
}
