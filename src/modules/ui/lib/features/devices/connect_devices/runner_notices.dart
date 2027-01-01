import 'dart:async';

import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_text.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:flutter/widgets.dart';

const String _serverDownTitle = "Can't reach the app server";
const String _tryNowLabel = 'Try now';

String? describeRunnerSummary({
  required List<Runner> runners,
  required AppServerStatus server,
}) {
  if (runners.isEmpty) {
    return null;
  }
  if (server.state == AppServerState.unreachable) {
    final String reachableRunners = describeReachableRunners(
      runners: runners,
      server: server,
    );
    return 'Runners: $reachableRunners';
  }
  return 'Runners: ${describeRunnerFleet(runners)}';
}

class RunnerNotices {
  const RunnerNotices({
    required this.deviceRepository,
    required this.runnerRepository,
    required this.workspaceRepository,
  });

  final DeviceRepository deviceRepository;
  final RunnerRepository runnerRepository;
  final WorkspaceRepository workspaceRepository;

  List<Widget> buildNotices(BuildContext context) {
    final String? thisRunnerProblem = runnerRepository.findThisRunnerProblem();
    final List<Runner> runners = runnerRepository.listRunners();
    final AppServerStatus server = workspaceRepository.findAppServerStatus();
    final bool isServerDown = server.state == AppServerState.unreachable;

    return <Widget>[
      if (thisRunnerProblem != null)
        _buildThisRunnerProblem(thisRunnerProblem),
      if (isServerDown) _buildServerDownBanner(context, server, runners),
    ];
  }

  Widget _buildThisRunnerProblem(String problem) {
    final List<PlaceOffer>? offers = runnerRepository.findThisDeviceOffers();
    final bool lacksSandbox =
        offers != null && findSandboxProblem(offers) != null;

    return RunnerProblemBanner(
      problem: problem,
      repair: lacksSandbox ? _buildSandboxRepair(offers) : null,
    );
  }

  Widget _buildSandboxRepair(List<PlaceOffer> offers) {
    return Wrap(
      spacing: AppSpacing.space3,
      runSpacing: AppSpacing.space3,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: <Widget>[
        SetUpSandboxButton(runnerRepository: runnerRepository),
        SandboxControls(
          isOn: !isSandboxOff(offers),
          runnerRepository: runnerRepository,
        ),
      ],
    );
  }

  Future<void> _retryAppServer(BuildContext context) {
    return runShowingRefusal(
      context: context,
      title: _serverDownTitle,
      actionLabel: _tryNowLabel,
      action: workspaceRepository.retryAppServer,
    );
  }

  Widget _buildServerDownBanner(
    BuildContext context,
    AppServerStatus server,
    List<Runner> runners,
  ) {
    final String outage = describeServerOutage(
      runners: runners,
      server: server,
      deviceNames: DeviceNames(deviceRepository.listDevices()),
    );

    return NoticeBanner(
      tone: BannerTone.attention,
      icon: AppIconKind.alert,
      title: _serverDownTitle,
      body: <Widget>[
        if (runners.isNotEmpty) Text(outage),
        const Text(serverNetworkHint),
        Text(describeServerRetry(server), style: context.textStyles.bodyMuted),
      ],
      actions: <Widget>[
        AppButton.secondary(
          label: _tryNowLabel,
          icon: AppIconKind.retry,
          onPressed: () => unawaited(_retryAppServer(context)),
        ),
      ],
    );
  }
}
