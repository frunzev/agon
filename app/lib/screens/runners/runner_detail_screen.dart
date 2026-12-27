import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/background/runner_presence.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/agent_subscription.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/job_repository.dart';
import 'package:agent_orchestration/data/repository/runner_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/data/rules/agent_login_places.dart';
import 'package:agent_orchestration/data/rules/device_roles.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/agent_place_text.dart';
import 'package:agent_orchestration/presentation/device_text.dart';
import 'package:agent_orchestration/presentation/host_text.dart';
import 'package:agent_orchestration/presentation/runner_text.dart';
import 'package:agent_orchestration/screens/runners.dart';
import 'package:agent_orchestration/screens/settings/start_at_login_section.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/terminals/terminal_offer.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/fact_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:agent_orchestration/widgets/page_section.dart';
import 'package:agent_orchestration/widgets/split_layout.dart';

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
    required this.runnerPresence,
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
  final RunnerPresence? runnerPresence;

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
    final RunnerPresence? startAtLoginPresence = isRunnerOnlyHome
        ? runnerPresence
        : null;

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
          AgentOffersSection(
            offers: thisDeviceOffers,
            onChanged: (List<AgentPlace> offers) =>
                unawaited(_chooseAgentOffers(context, offers)),
          ),
          ..._buildLoginSections(thisDeviceOffers),
        ],
        if (startAtLoginPresence != null)
          StartAtLoginSection(runnerPresence: startAtLoginPresence),
      ],
    );
  }

  List<Widget> _buildLoginSections(List<PlaceOffer> offers) {
    final List<RunnerAgent> extraLogins =
        agentLoginRepository.findStatus()?.extraLogins ??
        const <RunnerAgent>[];
    final List<Widget> sections = <Widget>[];
    for (final PlaceOffer offer in offers) {
      final AgentPlace place = offer.place;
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

  Future<void> _chooseAgentOffers(
    BuildContext context,
    List<AgentPlace> offers,
  ) {
    return runShowingRefusal(
      context: context,
      title: agentOffersTitle,
      actionLabel: changeSettingLabel,
      action: () => runnerRepository.chooseAgentOffers(offers),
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
