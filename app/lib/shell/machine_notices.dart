part of 'app_notice.dart';

const String _openRunnerLabel = 'Open runner';
const String _openDevicesLabel = 'Open devices';
const AppRoute _devicesPage = SectionRoute(AppSection.devices);

final class RunnerOutNotice extends AppNotice {
  const RunnerOutNotice({
    required this.runnerId,
    required this.runnerName,
    required this.waitingTaskCount,
  });

  final DeviceId runnerId;
  final String runnerName;
  final int waitingTaskCount;

  @override
  String get cause => 'outage of ${runnerId.value}';

  @override
  BannerTone get tone => BannerTone.danger;

  @override
  AppIconKind get icon => AppIconKind.offline;

  @override
  String get announcement => '$runnerName is offline';

  @override
  String get title => '$runnerName is out';

  @override
  String get body {
    if (waitingTaskCount == 0) {
      return 'It takes no tasks until it is back.';
    }
    return describeCount(
      waitingTaskCount,
      singular: 'task waits until it is back.',
      plural: 'tasks wait until it is back.',
    );
  }

  @override
  String get actionLabel => _openRunnerLabel;

  @override
  AppRoute get page => RunnerDetailRoute(runnerId);

  @override
  bool isShownOn(AppRoute route) => route == page;
}

final class MachineOutNotice extends AppNotice {
  const MachineOutNotice({required this.machineId, required this.machineName});

  final DeviceId machineId;
  final String machineName;

  @override
  String get cause => 'outage of ${machineId.value}';

  @override
  BannerTone get tone => BannerTone.danger;

  @override
  AppIconKind get icon => AppIconKind.offline;

  @override
  String get announcement => '$machineName is offline';

  @override
  String get title => '$machineName is out';

  @override
  String get body => 'It does not answer the app server.';

  @override
  String get actionLabel => _openDevicesLabel;

  @override
  AppRoute get page => _devicesPage;

  @override
  bool isShownOn(AppRoute route) => route == page;
}

final class MachineBackNotice extends AppNotice {
  const MachineBackNotice({
    required this.machineId,
    required this.machineName,
  });

  final DeviceId machineId;
  final String machineName;

  @override
  String get cause => 'return of ${machineId.value}';

  @override
  BannerTone get tone => BannerTone.neutral;

  @override
  AppIconKind get icon => AppIconKind.online;

  @override
  String get announcement => '$machineName is back online';

  @override
  String get title => announcement;

  @override
  String get body => 'It answers the app server again.';

  @override
  String get actionLabel => _openDevicesLabel;

  @override
  AppRoute get page => _devicesPage;

  @override
  bool isShownOn(AppRoute route) => false;
}

final class AppServerOutNotice extends AppNotice {
  const AppServerOutNotice();

  @override
  String get cause => 'outage of the app server';

  @override
  BannerTone get tone => BannerTone.danger;

  @override
  AppIconKind get icon => AppIconKind.offline;

  @override
  String get announcement => 'The app server is down';

  @override
  String get title => announcement;

  @override
  String get body => 'This device keeps trying to reach it.';

  @override
  String get actionLabel => _openDevicesLabel;

  @override
  AppRoute get page => _devicesPage;

  @override
  bool isShownOn(AppRoute route) => route == page;
}
