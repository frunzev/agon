import 'dart:async';

import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter/foundation.dart';

final class AccountArrival {
  AccountArrival({
    required NodeCommandChannel channel,
    required Listenable accountSignals,
  }) : _channel = channel,
       _accountSignals = accountSignals;

  final NodeCommandChannel _channel;
  final Listenable _accountSignals;
  final Completer<node.AccountSummary> _arrival =
      Completer<node.AccountSummary>();
  bool _hasStartedWaiting = false;

  Future<node.AccountSummary> waitForAccount() {
    if (!_hasStartedWaiting) {
      _hasStartedWaiting = true;
      _accountSignals.addListener(_checkForAccount);
    }
    return _arrival.future;
  }

  void _checkForAccount() {
    startBackgroundNodeWork(_completeWhenAccountExists);
  }

  Future<void> _completeWhenAccountExists() async {
    final node.StatusView status = await executeNodeCommand(
      _channel,
      const StatusCommand(),
    );
    final node.AccountSummary? account = status.account;
    if (account == null || _arrival.isCompleted) {
      return;
    }

    _accountSignals.removeListener(_checkForAccount);
    _arrival.complete(account);
  }
}
