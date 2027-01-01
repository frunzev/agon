import 'dart:async';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/features/agents/connect_agent/login_terminal_panel.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:flutter/widgets.dart';

LoginTerminal? findLoginTerminal({
  required AgentLoginRepository repository,
  required AgentSubscription subscription,
  required AgentPlace place,
}) {
  final LoginTerminal? terminal = repository.findTerminal();
  if (terminal == null ||
      terminal.subscription != subscription ||
      terminal.place != place) {
    return null;
  }
  return terminal;
}

class AgentLoginTerminal extends StatelessWidget {
  const AgentLoginTerminal({
    required this.terminal,
    required this.repository,
    super.key,
  });

  final LoginTerminal terminal;
  final AgentLoginRepository repository;

  @override
  Widget build(BuildContext context) {
    return LoginTerminalPanel(
      terminal: terminal,
      onType: (String keys) => _runTerminalAction(
        context,
        actionLabel: sendLabel,
        action: () => repository.typeIntoTerminal(keys),
      ),
      onClose: () => unawaited(
        _runTerminalAction(
          context,
          actionLabel: closeLabel,
          action: repository.closeTerminal,
        ),
      ),
    );
  }

  Future<ActionOutcome> _runTerminalAction(
    BuildContext context, {
    required String actionLabel,
    required PersonAction action,
  }) {
    return runShowingRefusal(
      context: context,
      title: describeAgentLoginTitle(
        subscription: terminal.subscription,
        place: terminal.place,
      ),
      actionLabel: actionLabel,
      action: action,
    );
  }
}
