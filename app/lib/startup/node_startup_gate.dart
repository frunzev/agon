import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/old_copy.dart';
import 'package:agent_orchestration/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/data/repository/data_of_another_device.dart';
import 'package:agent_orchestration/data/repository/device_to_pair_again.dart';
import 'package:agent_orchestration/presentation/problem_text.dart';
import 'package:agent_orchestration/startup/forgotten_device_problem.dart';
import 'package:agent_orchestration/startup/hosting_problem.dart';
import 'package:agent_orchestration/startup/node_app_start.dart';
import 'package:agent_orchestration/startup/node_startup.dart';
import 'package:agent_orchestration/startup/old_copy_page.dart';
import 'package:agent_orchestration/startup/other_device_data_page.dart';
import 'package:agent_orchestration/startup/pair_again_page.dart';
import 'package:agent_orchestration/startup/startup_pages.dart';
import 'package:agent_orchestration/startup/startup_stage.dart';
import 'package:agent_orchestration/theme/themed_app.dart';
import 'package:agent_orchestration/widgets/periodic_refresh.dart';

typedef StartedAppBuilder = Widget Function(StartedApp started);

class NodeStartupGate extends StatelessWidget {
  const NodeStartupGate({
    required this.startup,
    required this.buildStartedApp,
    super.key,
  });

  final NodeStartup startup;
  final StartedAppBuilder buildStartedApp;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(listenable: startup, builder: _buildStage);
  }

  Widget _buildStage(BuildContext context, Widget? _) {
    final StartupStage stage = startup.stage;

    switch (stage) {
      case StartupWaiting():
        return _showStartPage(const StartupWaitingPage());
      case StartupFailed():
        return _buildFailure(stage);
      case StartupFinished(:final StartedApp started):
        return buildStartedApp(started);
    }
  }

  Widget _buildFailure(StartupFailed failure) {
    switch (failure.problem) {
      case DeviceToPairAgain():
        return _showStartPage(
          PairAgainPage(
            onPairAgain: startup.setUpAgain,
            onRetry: startup.start,
          ),
        );
      case DataOfAnotherDevice():
        return _showStartPage(
          OtherDeviceDataPage(
            onPair: startup.setOtherDeviceDataAside,
            onRetry: startup.start,
          ),
        );
      case AppServerUnreachable():
        return PeriodicRefresh(
          onRefresh: () => unawaited(startup.lookForOldCopy()),
          child: _showStartPage(_buildUnreachablePage(failure)),
        );
      default:
        return _showStartPage(_buildProblemPage(failure.problem));
    }
  }

  Widget _showStartPage(Widget page) {
    final Key dialogsCloseWithTheirPage = ValueKey<Type>(page.runtimeType);

    return ThemedApp(
      key: dialogsCloseWithTheirPage,
      appearanceSetting: startup.appearanceSetting,
      home: page,
    );
  }

  Widget _buildUnreachablePage(StartupFailed failure) {
    final OldCopy? oldCopy = failure.oldCopy;
    if (oldCopy == null) {
      return SilentServerPage(
        onRetry: startup.goOnWithRunningNode,
        networkReachRepository: startup.openNetworkReach(),
      );
    }
    return OldCopyPage(
      copy: oldCopy,
      onRetry: startup.goOnWithRunningNode,
      onUseCopy: startup.useOldCopy,
      networkReachRepository: startup.openNetworkReach(),
    );
  }

  Widget _buildProblemPage(Object problem) {
    return StartupProblemPage(
      problem: describeProblemForPeople(problem) ?? problem.toString(),
      onRetry: startup.start,
      onSetUpAgain: _chooseSetUpAgainAction(problem),
    );
  }

  VoidCallback? _chooseSetUpAgainAction(Object problem) {
    final bool canForgetThisDevice =
        isForgottenDeviceProblem(problem) ||
        isDamagedDeviceRecordProblem(problem);
    if (!canForgetThisDevice) {
      return null;
    }
    return startup.setUpAgain;
  }
}
