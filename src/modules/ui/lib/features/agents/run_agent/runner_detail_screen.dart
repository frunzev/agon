import 'dart:async';

import 'package:agent_orchestration/features/agents/choose_agent/api.dart';
import 'package:agent_orchestration/features/agents/connect_agent/api.dart';
import 'package:agent_orchestration/features/agents/run_agent/runner_link_banner.dart';
import 'package:agent_orchestration/features/agents/run_agent/runner_link_watch.dart';
import 'package:agent_orchestration/features/agents/run_agent/running_steps.dart';
import 'package:agent_orchestration/features/agents/run_agent/running_steps_list.dart';
import 'package:agent_orchestration/features/agents/shared/agent_login_places.dart';
import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:agent_orchestration/shared/presentation/host_text.dart';
import 'package:agent_orchestration/shared/presentation/runner_text.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:agent_orchestration/shared/widgets/split_layout.dart';
import 'package:flutter/widgets.dart';

const String _pauseLabel = 'Pause new runs';
const String _resumeLabel = 'Resume new runs';

class RunnerDetailScreen extends StatelessWidget {
  const RunnerDetailScreen({
    required this.deviceId,
    required this.runnerRepository,
    required this.agentLoginRepository,
    required this.deviceRepository,
    required this.workspaceRepository,
    required this.taskRepository,
    required this.jobRepository,
    required this.workflowRepository,
    required this.clock,
    required this.navigation,
    required this.ownSettings,
    super.key,
  });

  final DeviceId deviceId;
  final RunnerRepository runnerRepository;
  final AgentLoginRepository agentLoginRepository;
  final DeviceRepository deviceRepository;
  final WorkspaceRepository workspaceRepository;
  final TaskRepository taskRepository;
  final JobRepository jobRepository;
  final WorkflowRepository workflowRepository;
  final Clock clock;
  final AppNavigation navigation;
  final List<Widget> ownSettings;

  @override
  Widget build(BuildContext context) {
    return RunnerLinkWatch(
      key: ValueKey<DeviceId>(deviceId),
      checkLink: _checkLink,
      builder: _buildLivePage,
    );
  }

  Future<RunnerLink?> _checkLink() async {
    final bool isThisDevice = deviceRepository.currentDevice().id == deviceId;
    if (isThisDevice || !runnerRepository.findRunner(deviceId).online) {
      return null;
    }
    return await runnerRepository.checkLink(deviceId);
  }

  Widget _buildLivePage(BuildContext context, RunnerLink? link) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        runnerRepository,
        agentLoginRepository,
        deviceRepository,
        workspaceRepository,
        taskRepository,
        jobRepository,
      ]),
      builder: (BuildContext context, Widget? _) => _buildPage(context, link),
    );
  }

  Widget _buildPage(BuildContext context, RunnerLink? link) {
    final Runner runner = runnerRepository.findRunner(deviceId);
    final Device device = deviceRepository.findDevice(deviceId);
    final String lastSeen = describeLastSeen(device.lastSeen, clock.now());
    final Device thisDevice = deviceRepository.currentDevice();
    final bool isThisDevice = device.id == thisDevice.id;
    final List<PlaceOffer>? thisDeviceOffers = isThisDevice
        ? runnerRepository.findThisDeviceOffers()
        : null;
    final bool isRunnerOnlyHome =
        isThisDevice && roleShowsOnlyRunnerStatus(thisDevice.role);
    final bool canOpenTerminal = offersTerminal(
      runner: runner,
      thisDevice: thisDevice,
    );

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: device.name,
          backLink: isRunnerOnlyHome
              ? null
              : BackLink(label: 'Devices', onPressed: navigation.closeRoute),
          summary: <TextSegment>[
            TextSegment(
              describeRunnerSummary(
                runner: runner,
                lastSeen: lastSeen.toLowerCase(),
              ),
            ),
          ],
          actions: <Widget>[
            if (canOpenTerminal)
              AppButton.secondary(
                label: openTerminalLabel,
                icon: AppIconKind.terminal,
                onPressed: () =>
                    navigation.openRoute(RunnerTerminalRoute(deviceId)),
              ),
            _buildPauseButton(context, runner, device.name),
          ],
        ),
        if (runner.online && link == RunnerLink.unreachable)
          RunnerLinkBanner(deviceName: device.name),
        SplitLayout(
          start: PageSection(
            title: 'How runs work here',
            children: <Widget>[_buildFacts(runner, device)],
          ),
          end: PageSection(
            title: 'Running now',
            children: <Widget>[_buildRunningSteps()],
          ),
        ),
        if (thisDeviceOffers != null) ...<Widget>[
          SandboxSection(
            offers: thisDeviceOffers,
            runnerRepository: runnerRepository,
          ),
          ..._buildLoginSections(thisDeviceOffers),
        ],
        if (isRunnerOnlyHome) ...ownSettings,
      ],
    );
  }

  List<Widget> _buildLoginSections(List<PlaceOffer> offers) {
    final AgentLoginStatus? status = agentLoginRepository.findStatus();
    final List<RunnerAgent> leftLogins =
        status?.leftLogins ?? const <RunnerAgent>[];
    final List<Widget> sections = <Widget>[
      if (leftLogins.isNotEmpty)
        LeftLoginsSection(
          leftLogins: leftLogins,
          repository: agentLoginRepository,
        ),
    ];
    for (final PlaceOffer offer in offers) {
      final AgentPlace place = offer.place;
      final List<RunnerAgent> extraLogins =
          status?.listExtraLogins(place) ?? const <RunnerAgent>[];
      for (final AgentSubscription subscription in listSubscriptionsWithLogin(
        place,
        extraLogins,
      )) {
        sections.add(
          AgentLoginSection(
            key: ValueKey<(AgentSubscription, AgentPlace)>((
              subscription,
              place,
            )),
            subscription: subscription,
            place: place,
            repository: agentLoginRepository,
          ),
        );
      }
    }
    return sections;
  }

  Widget _buildPauseButton(
    BuildContext context,
    Runner runner,
    String deviceName,
  ) {
    if (runner.acceptingNewRuns) {
      return AppButton.secondary(
        label: _pauseLabel,
        onPressed: () => unawaited(_pauseNewRuns(context, deviceName)),
      );
    }
    return AppButton.secondary(
      label: _resumeLabel,
      icon: AppIconKind.play,
      onPressed: () => unawaited(_resumeNewRuns(context, deviceName)),
    );
  }

  Future<void> _pauseNewRuns(BuildContext context, String deviceName) {
    return runShowingRefusal(
      context: context,
      title: deviceName,
      actionLabel: _pauseLabel,
      action: () => runnerRepository.pauseRunner(deviceId),
    );
  }

  Future<void> _resumeNewRuns(BuildContext context, String deviceName) {
    return runShowingRefusal(
      context: context,
      title: deviceName,
      actionLabel: _resumeLabel,
      action: () => runnerRepository.resumeRunner(deviceId),
    );
  }

  Widget _buildFacts(Runner runner, Device device) {
    final bool isThisDevice = device.id == deviceRepository.currentDevice().id;

    return FactList(
      facts: <Fact>[
        if (runner.labels.isNotEmpty)
          Fact.chips(term: 'Labels', chips: runner.labels),
        if (!isThisDevice)
          Fact(
            term: agentPlaceTitle,
            description: <TextSegment>[
              TextSegment(describeRunnerOffers(runner.offers)),
            ],
          ),
        if (runner.offers.contains(AgentPlace.container))
          Fact(
            term: containerNetworkTitle,
            description: describeContainerNetwork(runner.allowedHosts),
          ),
        Fact(
          term: 'Device key',
          description: <TextSegment>[TextSegment(device.keyKind.label)],
        ),
      ],
    );
  }

  Widget _buildRunningSteps() {
    return RunningStepsList(
      runningSteps: findStepsRunningOn(
        deviceId: deviceId,
        taskRepository: taskRepository,
        jobRepository: jobRepository,
      ),
      workflows: workflowRepository.listWorkflows(),
      clock: clock,
      navigation: navigation,
    );
  }
}
