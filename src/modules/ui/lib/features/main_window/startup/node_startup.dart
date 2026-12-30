import 'dart:async';
import 'dart:ui';

import 'package:agent_orchestration/features/main_window/startup/node_app_start.dart';
import 'package:agent_orchestration/features/main_window/startup/node_stop_logging.dart';
import 'package:agent_orchestration/features/main_window/startup/old_copy.dart';
import 'package:agent_orchestration/features/main_window/startup/running_node.dart';
import 'package:agent_orchestration/features/main_window/startup/startup_stage.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/appearance_store.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';
import 'package:flutter/foundation.dart';

typedef AppStart = Future<StartedApp> Function();
typedef OldCopySearch = Future<OldCopyFinding> Function();
typedef NetworkReachOpening = NetworkReachRepository Function();

final class NodeStartup extends ChangeNotifier {
  NodeStartup({
    required AppStart startApp,
    required AppStart startAppAsNewDevice,
    required AppStart startAppOnOldCopy,
    required AppStart startAppSettingDataAside,
    required AppStart startAppOnRunningNode,
    required OldCopySearch findOldCopy,
    required this.openNetworkReach,
  }) : _startApp = startApp,
       _startAppAsNewDevice = startAppAsNewDevice,
       _startAppOnOldCopy = startAppOnOldCopy,
       _startAppSettingDataAside = startAppSettingDataAside,
       _startAppOnRunningNode = startAppOnRunningNode,
       _findOldCopy = findOldCopy;

  final NetworkReachOpening openNetworkReach;
  final AppStart _startApp;
  final AppStart _startAppAsNewDevice;
  final AppStart _startAppOnOldCopy;
  final AppStart _startAppSettingDataAside;
  final AppStart _startAppOnRunningNode;
  final OldCopySearch _findOldCopy;
  AppearanceSetting? _appearanceSetting;
  StartupStage _stage = const StartupWaiting();
  Future<StartedApp>? _latestAttempt;

  AppearanceSetting? get appearanceSetting => _appearanceSetting;

  StartupStage get stage => _stage;

  Future<void> loadAppearanceSetting(AppearanceStore store) async {
    _appearanceSetting = await AppearanceSetting.load(store);
    notifyListeners();
  }

  void start() {
    unawaited(_follow(_startApp()));
  }

  void setUpAgain() {
    unawaited(_follow(_startAppAsNewDevice()));
  }

  void useOldCopy() {
    unawaited(_follow(_startAppOnOldCopy()));
  }

  void goOnWithRunningNode() {
    unawaited(_follow(_startAppOnRunningNode()));
  }

  void setOtherDeviceDataAside() {
    unawaited(_follow(_startAppSettingDataAside()));
  }

  Future<void> lookForOldCopy() async {
    final StartupStage stage = _stage;
    if (stage is! StartupFailed) {
      return;
    }

    final OldCopyFinding finding = await _findOldCopy();
    if (!identical(stage, _stage)) {
      return;
    }
    if (finding.isServerBack) {
      goOnWithRunningNode();
    } else {
      _show(StartupFailed(stage.problem, oldCopy: finding.oldCopy));
    }
  }

  Future<AppExitResponse> stopBeforeExit() async {
    final RunningNode? runningNode = _findRunningNode();
    if (runningNode != null) {
      await _stopLoggingProblems(runningNode);
    }
    return AppExitResponse.exit;
  }

  RunningNode? _findRunningNode() {
    final StartupStage stage = _stage;
    if (stage is! StartupFinished) {
      return null;
    }
    return stage.started.runningNode;
  }

  Future<void> _follow(Future<StartedApp> attempt) async {
    _latestAttempt = attempt;
    _show(const StartupWaiting());

    final StartupStage outcome = await _awaitOutcome(attempt);
    if (identical(attempt, _latestAttempt)) {
      _show(outcome);
    }
  }

  void _show(StartupStage stage) {
    _stage = stage;
    notifyListeners();
  }
}

Future<void> _stopLoggingProblems(RunningNode runningNode) async {
  try {
    await runningNode.stop();
  } on Object catch (problem, stackTrace) {
    logNodeStopProblem(problem, stackTrace);
  }
}

Future<StartupStage> _awaitOutcome(Future<StartedApp> attempt) async {
  try {
    return StartupFinished(await attempt);
  } on Object catch (problem) {
    return StartupFailed(problem, oldCopy: null);
  }
}
