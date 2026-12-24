import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/agent_login.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/presentation/agent_login_text.dart';
import 'package:agent_orchestration/screens/runners/login_terminal_panel.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';

LoginTerminal? findLoginTerminal({
  required AgentLoginRepository repository,
  required AgentKind agent,
  required AgentPlace place,
}) {
  final LoginTerminal? terminal = repository.findTerminal();
  if (terminal == null || terminal.agent != agent || terminal.place != place) {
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

  Future<void> _runTerminalAction(
    BuildContext context, {
    required String actionLabel,
    required PersonAction action,
  }) {
    return runShowingRefusal(
      context: context,
      title: describeAgentLoginTitle(
        agent: terminal.agent,
        place: terminal.place,
      ),
      actionLabel: actionLabel,
      action: action,
    );
  }
}
