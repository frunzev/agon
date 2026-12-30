import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/features/main_window/notices/machine_outages.dart';
import 'package:agent_orchestration/features/main_window/notices/notice_causes.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/listed_tasks.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:flutter/foundation.dart';

final class NoticeTracker extends ChangeNotifier {
  NoticeTracker(this._dependencies) {
    _notices = _readNotices();
    _causes.addListener(_refresh);
  }

  final AppDependencies _dependencies;
  final MachineOutages _outages = MachineOutages();
  late final Listenable _causes = Listenable.merge(<Listenable>[
    watchListedTasks(_dependencies),
    _dependencies.jobRepository,
    _dependencies.runnerRepository,
    _dependencies.deviceRepository,
    _dependencies.workspaceRepository,
    _dependencies.workflowRepository,
    _dependencies.projectRepository,
  ]);
  List<AppNotice> _notices = const <AppNotice>[];

  List<AppNotice> get notices => _notices;

  @override
  void dispose() {
    _causes.removeListener(_refresh);
    super.dispose();
  }

  void _refresh() {
    _notices = _readNotices();
    notifyListeners();
  }

  List<AppNotice> _readNotices() {
    final DeviceRepository deviceRepository = _dependencies.deviceRepository;
    final List<Device> devices = deviceRepository.listDevices();
    if (devices.isEmpty) {
      return const <AppNotice>[];
    }

    final Device thisDevice = deviceRepository.currentDevice();
    if (roleShowsOnlyRunnerStatus(thisDevice.role)) {
      return const <AppNotice>[];
    }

    _outages.follow(deviceRepository.listOfflineDeviceIds());
    final List<ListedTask> tasks = readListedTasksAndJobs(_dependencies);
    final List<Runner> runners = _dependencies.runnerRepository.listRunners();
    final AppServerStatus appServer = _dependencies.workspaceRepository
        .findAppServerStatus();

    return List<AppNotice>.unmodifiable(<AppNotice>[
      ...findWaitingTaskNotices(tasks),
      ...findTaskWithoutRunnerNotices(tasks: tasks, runners: runners),
      if (appServer.state == AppServerState.unreachable)
        const AppServerOutNotice(),
      ...findMachineNotices(
        devices: devices,
        outages: _outages,
        runners: runners,
        tasks: tasks,
        workflows: _dependencies.workflowRepository.listWorkflows(),
        projects: _dependencies.projectRepository.listProjects(
          _dependencies.workspaceRepository.currentWorkspace().id,
        ),
      ),
    ]);
  }
}
