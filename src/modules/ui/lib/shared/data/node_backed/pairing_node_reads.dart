import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/pairing_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/pairing_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_failure.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:agent_orchestration/shared/data/server_waiting.dart';
import 'package:flutter/foundation.dart';

const String _wordsDifferedExplanation =
    'The words differed, so this device was not paired. If your other device '
    'approved it, revoke it there. Then start again with a new code.';

Future<node.PairingRequestScreen?> readPairingRequestWhileCurrent({
  required NodeCommandChannel channel,
  required String code,
  required bool Function(String code) isCurrentCode,
}) async {
  final node.PairingRequestScreen screen;
  try {
    screen = await channel.execute(PairingRequestCommand(code: code));
  } on NodeCommandFailure catch (failure, stackTrace) {
    if (!isCurrentCode(code)) {
      return null;
    }
    Error.throwWithStackTrace(translateNodeFailure(failure), stackTrace);
  }

  if (!isCurrentCode(code)) {
    return null;
  }
  return screen;
}

Future<String?> findApproverName({
  required NodeCommandChannel channel,
  required node.AccountSummary account,
}) async {
  final DeviceId? approverId = account.device.approvedBy;
  if (approverId == null) {
    return null;
  }

  final List<node.DeviceView> devices = await executeNodeCommand(
    channel,
    const ListDevicesCommand(),
  );
  try {
    return findDeviceName(devices, approverId);
  } on RecordNotFound {
    return null;
  }
}

Future<List<String>> readRunnerLabels(NodeCommandChannel channel) async {
  final node.StatusView? status = await askUntilServerAnswers(
    () => executeNodeCommand(channel, const StatusCommand()),
    isUnwanted: () => false,
  );
  return status?.runnerSettings?.labels ?? const <String>[];
}

Future<PairingOutcome> createAccountOnThisComputer({
  required NodeCommandChannel channel,
  required String workspaceName,
  required String deviceName,
  required DeviceRole role,
}) async {
  refuseBadHostedAccountNames(
    workspaceName: workspaceName,
    deviceName: deviceName,
  );

  final node.AccountSummary account = await executeNodeCommand(
    channel,
    CreateHostedAccountCommand(
      workspaceName: workspaceName,
      deviceName: deviceName,
      role: role,
    ),
  );
  return mapPairingOutcomeFromNode(
    account,
    runnerLabels: await readRunnerLabels(channel),
    approverName: null,
  );
}

Future<void> _passOnWordsAnswer({
  required NodeCommandChannel channel,
  required WaitingJoin? waitingJoin,
}) async {
  switch (waitingJoin) {
    case WaitingJoin(
      wordsAnswer: JoinWordsAnswer.match,
      :final List<String> fingerprintWords,
    ):
      await executeNodeCommand(
        channel,
        ConfirmJoinWordsCommand(fingerprintWords: fingerprintWords),
      );
    case WaitingJoin(wordsAnswer: JoinWordsAnswer.differ):
      await executeNodeCommand(channel, const RefuseJoinWordsCommand());
      throw PeopleFacingRefusal(_wordsDifferedExplanation);
    case WaitingJoin(wordsAnswer: null) || null:
      return;
  }
}

Future<PairingOutcome?> waitForJoinAnswer({
  required NodeCommandChannel channel,
  required node.PendingJoin pending,
  required Duration pollInterval,
  required void Function(WaitingJoin? waitingJoin) showWaitingJoin,
  required WaitingJoin? Function() findWaitingJoin,
  required ValueGetter<bool> isLeft,
}) async {
  while (true) {
    await Future<void>.delayed(pollInterval);
    if (isLeft()) {
      return null;
    }
    await _passOnWordsAnswer(channel: channel, waitingJoin: findWaitingJoin());
    final node.JoinStatusView? status = await askUntilServerAnswers(
      () => executeNodeCommand(channel, const JoinStatusCommand()),
      isUnwanted: () =>
          isLeft() || findWaitingJoin()?.wordsAnswer == JoinWordsAnswer.differ,
    );
    if (isLeft() && status is! node.JoinApproved) {
      return null;
    }
    switch (status) {
      case null:
        continue;
      case node.JoinWaiting():
        showWaitingJoin(mapWaitingJoinFromNode(pending, status));
        continue;
      case node.JoinApproved(:final node.AccountSummary account):
        return mapPairingOutcomeFromNode(
          account,
          runnerLabels: await readRunnerLabels(channel),
          approverName: await askUntilServerAnswers<String?>(
            () => findApproverName(channel: channel, account: account),
            isUnwanted: () => false,
          ),
        );
      case node.JoinRejected():
        throw PeopleFacingRefusal('The other device rejected this pairing');
      case node.JoinExpired():
        throw PeopleFacingRefusal(
          'The pairing code expired before it was approved',
        );
    }
  }
}
