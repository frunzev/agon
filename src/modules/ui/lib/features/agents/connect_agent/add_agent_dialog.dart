import 'dart:async';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_terminal.dart';
import 'package:agent_orchestration/features/agents/connect_agent/login_computers.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/node_backed/background_node_work.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:agent_orchestration/shared/widgets/forms/choice_list_field.dart';
import 'package:flutter/widgets.dart';

const String cancelAddingLabel = 'Cancel';
const String logInAndAddLabel = 'Log in and add';
const String chooseComputerText = 'Choose where it runs, then log in once.';
const String noLoginComputerText =
    'No computer can run agents now. Set one up in Devices.';

String describeAddAgentTitle(AgentSubscription subscription) {
  return 'Add ${subscription.label}';
}

class AddAgentDialog extends StatefulWidget {
  const AddAgentDialog({
    required this.subscription,
    required this.computers,
    required this.repository,
    super.key,
  });

  final AgentSubscription subscription;
  final List<LoginComputer> computers;
  final AgentLoginRepository repository;

  @override
  State<AddAgentDialog> createState() => _AddAgentDialogState();
}

class _AddAgentDialogState extends State<AddAgentDialog> {
  late LoginComputer? _chosen = widget.computers.firstOrNull;
  LoginTerminal? _terminal;

  @override
  void initState() {
    super.initState();
    widget.repository.addListener(_followLogin);
  }

  @override
  void dispose() {
    widget.repository.removeListener(_followLogin);
    if (_terminal != null) {
      startBackgroundNodeWork(widget.repository.closeTerminal);
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final LoginTerminal? terminal = _terminal;
    final AgentPlace? loginPlace = _chosen?.loginPlace;

    return AppDialog(
      title: describeAddAgentTitle(widget.subscription),
      content: terminal == null
          ? _buildComputerChoice(context)
          : <Widget>[
              AgentLoginTerminal(
                terminal: terminal,
                repository: widget.repository,
              ),
            ],
      actions: <Widget>[
        if (terminal == null)
          AppButton.secondary(
            label: cancelAddingLabel,
            onPressed: Navigator.of(context).pop,
          ),
        if (terminal == null)
          AppButton.primary(
            label: logInAndAddLabel,
            onPressed: loginPlace == null
                ? null
                : () => unawaited(_openTerminal(context, loginPlace)),
          ),
      ],
    );
  }

  List<Widget> _buildComputerChoice(BuildContext context) {
    final LoginComputer? chosen = _chosen;
    if (chosen == null) {
      return const <Widget>[Text(noLoginComputerText)];
    }

    final String? elsewhereHint = chosen.elsewhereHint;
    return <Widget>[
      const Text(chooseComputerText),
      ChoiceListField<DeviceId>(
        options: <ChoiceOption<DeviceId>>[
          for (final LoginComputer computer in widget.computers)
            ChoiceOption<DeviceId>(
              value: computer.deviceId,
              title: computer.name,
              detail: computer.standing,
            ),
        ],
        selected: chosen.deviceId,
        onChanged: _chooseComputer,
      ),
      if (elsewhereHint != null)
        Text(elsewhereHint, style: context.textStyles.bodyMuted),
      if (chosen.loginPlace == AgentPlace.container)
        Text(loginStaysInSandboxText, style: context.textStyles.bodyMuted),
    ];
  }

  void _chooseComputer(DeviceId deviceId) {
    setState(() {
      _chosen = widget.computers.firstWhere(
        (LoginComputer computer) => computer.deviceId == deviceId,
      );
    });
  }

  Future<void> _openTerminal(BuildContext context, AgentPlace place) async {
    await runShowingRefusal(
      context: context,
      title: describeAddAgentTitle(widget.subscription),
      actionLabel: logInAndAddLabel,
      action: () => widget.repository.openTerminal(
        widget.subscription.agent,
        place,
        subscriptionNumber: widget.subscription.number,
      ),
    );
  }

  void _followLogin() {
    final AgentPlace? loginPlace = _chosen?.loginPlace;
    if (loginPlace == null) {
      return;
    }

    final LoginTerminal? terminal = findLoginTerminal(
      repository: widget.repository,
      subscription: widget.subscription,
      place: loginPlace,
    );
    final bool hasLoginEnded = _terminal != null && terminal == null;
    setState(() => _terminal = terminal);
    if (hasLoginEnded) {
      Navigator.of(context).pop();
    }
  }
}
