import 'package:agent_orchestration/features/devices/connect_devices/all_devices_section.dart';
import 'package:agent_orchestration/features/devices/connect_devices/device_presence_watch.dart';
import 'package:agent_orchestration/features/devices/connect_devices/runner_notices.dart';
import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/features/workspaces/api.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/parts/scope_catalog_lookup.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';

const String _pageTitle = 'Devices';

class DevicesScreen extends StatelessWidget {
  const DevicesScreen({
    required this.deviceRepository,
    required this.runnerRepository,
    required this.pairingRepository,
    required this.workspaceRepository,
    required this.projectRepository,
    required this.jobRepository,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final DeviceRepository deviceRepository;
  final RunnerRepository runnerRepository;
  final PairingRepository pairingRepository;
  final WorkspaceRepository workspaceRepository;
  final ProjectRepository projectRepository;
  final JobRepository jobRepository;
  final Clock clock;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return DevicePresenceWatch(
      refreshDevices: deviceRepository.refreshDevices,
      child: ListenableBuilder(
        listenable: Listenable.merge(<Listenable>[
          deviceRepository,
          runnerRepository,
          workspaceRepository,
        ]),
        builder: _buildPage,
      ),
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final String? runnerSummary = describeRunnerSummary(
      runners: runnerRepository.listRunners(),
      server: workspaceRepository.findAppServerStatus(),
    );
    final RunnerNotices runnerNotices = RunnerNotices(
      deviceRepository: deviceRepository,
      runnerRepository: runnerRepository,
      workspaceRepository: workspaceRepository,
    );

    final List<Device> terminalRunners = _listTerminalRunners();

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: _pageTitle,
          summary: <TextSegment>[
            if (runnerSummary != null) TextSegment(runnerSummary),
          ],
          actions: <Widget>[
            if (terminalRunners.isNotEmpty)
              NewTerminalButton(
                runners: terminalRunners,
                navigation: navigation,
              ),
          ],
        ),
        ...runnerNotices.buildNotices(context),
        WorkspaceDevicesSection(
          workspaceRepository: workspaceRepository,
          deviceRepository: deviceRepository,
          runnerRepository: runnerRepository,
          clock: clock,
          navigation: navigation,
        ),
        AllDevicesSection(
          deviceRepository: deviceRepository,
          runnerRepository: runnerRepository,
          pairingRepository: pairingRepository,
          jobRepository: jobRepository,
          workspaceRepository: workspaceRepository,
          catalog: collectScopeCatalog(
            workspaceRepository: workspaceRepository,
            projectRepository: projectRepository,
          ),
          clock: clock,
          navigation: navigation,
        ),
      ],
    );
  }

  List<Device> _listTerminalRunners() {
    final Device thisDevice = deviceRepository.currentDevice();
    final AppServerStatus server = workspaceRepository.findAppServerStatus();
    final Set<DeviceId> offeringDeviceIds = <DeviceId>{
      for (final Runner runner in runnerRepository.listRunners())
        if (offersNewTerminal(
          runner: runner,
          server: server,
          thisDevice: thisDevice,
        ))
          runner.deviceId,
    };
    return <Device>[
      for (final Device device in deviceRepository.listDevices())
        if (offeringDeviceIds.contains(device.id)) device,
    ];
  }
}
