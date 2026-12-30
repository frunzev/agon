import 'dart:math';

import 'package:agent_orchestration/features/workspaces/choose_devices/workspace_devices_section.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/notice_banner.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../shared/bridge/support/hostile_texts.dart';
import '../../../../shared/bridge/support/random_moments.dart';
import '../../../../support/app_harness.dart';
import '../../../../support/fakes.dart';
import '../../../../support/gallery/gallery_identifiers.dart';
import '../../../../support/gallery/gallery_pairing.dart';
import '../../../../support/gallery/gallery_workspaces.dart';
import '../../../../support/random_device_records.dart';
import '../../../../support/random_inputs.dart';
import '../../../../support/sample_runners.dart';
import '../../../../support/screens/refused_action_properties.dart';
import '../../../../support/widget_harness.dart';

const WorkspaceId devicesPageWorkspaceId = GalleryWorkspaceIds.acme;
const String workspaceSectionTitle = 'In acme';
const String allDevicesSectionTitle = 'All your devices';
const int _mostChangesBehind = 50;

Device buildLiveMember(Device record, {required DeviceRole role}) {
  final Set<WorkspaceId> workspaces = <WorkspaceId>{
    devicesPageWorkspaceId,
    ...record.workspaces,
  };
  return Device(
    id: record.id,
    name: record.name,
    role: role,
    kind: record.kind,
    keyKind: record.keyKind,
    signingPublicKey: record.signingPublicKey,
    sealingPublicKey: record.sealingPublicKey,
    workspaces: workspaces.toList(),
    workspacesNamedByServer: <WorkspaceId>{
      ...workspaces,
      ...record.workspacesNamedByServer,
    }.toList(),
    pairedAt: record.pairedAt,
    approvedBy: null,
    lastSeen: record.lastSeen,
    revoked: false,
  );
}

List<Device> randomPageDevices(Random random) {
  final Device record = randomDeviceRecord(random, approvedBy: null);
  final DeviceRole clientRole = roleShowsOnlyRunnerStatus(record.role)
      ? DeviceRole.clientAndRunner
      : record.role;
  final Device thisDevice = buildLiveMember(record, role: clientRole);
  return <Device>[thisDevice, ...randomDeviceRecords(random)];
}

Runner randomRunnerOn(Random random, DeviceId deviceId) {
  final Runner template = randomRunner(random);
  return Runner(
    deviceId: deviceId,
    labels: template.labels,
    slotsTotal: template.slotsTotal,
    slotsBusy: template.slotsBusy,
    link: template.link,
    online: template.online,
    acceptingNewRuns: template.acceptingNewRuns,
    offers: template.offers,
    allowedHosts: template.allowedHosts,
  );
}

List<Runner> _randomPageRunners(Random random, List<Device> devices) {
  return <Runner>[
    for (final Device device in devices)
      if (!device.revoked && random.nextBool())
        randomRunnerOn(random, device.id),
  ];
}

BackupCopy? _randomBackupCopy(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return BackupCopy(
    changesBehind: random.nextInt(_mostChangesBehind),
    verifiedAt: randomPreciseMoment(random),
  );
}

AppServerGroup _randomServerGroup(Random random, List<Device> devices) {
  return AppServerGroup(
    members: <AppServerMember>[
      for (final Device device in devices)
        if (random.nextInt(3) == 0)
          AppServerMember(
            deviceId: device.id,
            standing: pickOne(random, ServerStanding.values),
            copy: _randomBackupCopy(random),
          ),
    ],
    canKeepBackup: false,
  );
}

List<PlaceOffer>? _randomOffers(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return <PlaceOffer>[
    for (final AgentPlace place in AgentPlace.values)
      if (random.nextBool())
        PlaceOffer(place: place, problem: randomOptionalHostileText(random)),
  ];
}

String? _randomRunnerProblem(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return 'problem ${randomHostileText(random)}';
}

AppDependencies buildRandomDevicesDependencies(Random random) {
  final AppDependencies gallery = buildGalleryDependencies();
  final List<Device> devices = randomPageDevices(random);
  final List<Runner> runners = _randomPageRunners(random, devices);
  final DeviceId thisDeviceId = devices.first.id;
  final FakeDeviceRepository deviceRepository = FakeDeviceRepository(
    devices: devices,
    currentDeviceId: thisDeviceId,
    peerAddressProblem: null,
    gitlessFolderPaths: const <String>{},
  );
  final FakeWorkspaceRepository workspaceRepository = FakeWorkspaceRepository(
    workspaces: galleryWorkspaces,
    currentWorkspaceId: devicesPageWorkspaceId,
    appServerStatus: randomServerStatusFor(random, runners),
    appServerGroup: _randomServerGroup(random, devices),
    currentDeviceId: thisDeviceId,
    clock: gallery.clock,
  );

  return replaceRepositories(
    gallery,
    deviceRepository: deviceRepository,
    workspaceRepository: workspaceRepository,
    runnerRepository: FakeRunnerRepository(
      runners: runners,
      deviceRepository: deviceRepository,
      workspaceRepository: workspaceRepository,
      thisDeviceOffers: _randomOffers(random),
      thisRunnerProblem: _randomRunnerProblem(random),
    ),
    pairingRepository: FakePairingRepository(
      session: null,
      request: null,
      clock: gallery.clock,
      deviceRepository: deviceRepository,
      joinOutcome: galleryPairingOutcome,
    ),
  );
}

Future<AppNavigation> _pumpDevicesPageAt(
  WidgetTester tester, {
  required Size size,
  required AppDependencies dependencies,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  return await pumpApp(
    tester,
    size: size,
    route: const SectionRoute(AppSection.devices),
    dependencies: dependencies,
  );
}

Future<AppNavigation> pumpDevicesPage(
  WidgetTester tester, {
  required Random random,
  required AppDependencies dependencies,
}) {
  return _pumpDevicesPageAt(
    tester,
    size: randomActionWindowSize(random),
    dependencies: dependencies,
  );
}

Future<AppNavigation> pumpCompactDevicesPage(
  WidgetTester tester, {
  required Random random,
  required AppDependencies dependencies,
}) {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: LayoutSize.mediumMinimumWidth - 1,
  );
  return _pumpDevicesPageAt(
    tester,
    size: Size(width, desktopHeight),
    dependencies: dependencies,
  );
}

Future<AppNavigation> pumpWideDevicesPage(
  WidgetTester tester, {
  required Random random,
  required AppDependencies dependencies,
}) {
  final double width = randomWidth(
    random,
    least: desktopWidth,
    most: widestWidth,
  );
  return _pumpDevicesPageAt(
    tester,
    size: Size(width, desktopHeight),
    dependencies: dependencies,
  );
}

List<Device> listLiveMembers(AppDependencies dependencies) {
  final List<Device> devices = dependencies.deviceRepository.listDevices();
  return listWorkspaceMembers(
    devices: devices,
    workspaceId: devicesPageWorkspaceId,
  );
}

Finder findDevicesSection(String title) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is PageSection && widget.title == title,
  );
}

Finder findSectionRow(String sectionTitle, DeviceId deviceId) {
  return find.descendant(
    of: findDevicesSection(sectionTitle),
    matching: find.byKey(ValueKey<DeviceId>(deviceId)),
  );
}

Finder findTextInRow(Finder row, String text) {
  return find.descendant(of: row, matching: find.text(text));
}

Finder findSlotsInRow(Finder row, String slots) {
  return find.descendant(
    of: row,
    matching: find.byWidgetPredicate(
      (Widget widget) =>
          (widget is Text && widget.data == slots) ||
          (widget is Semantics && widget.properties.label == slots),
    ),
  );
}

Future<AppDependencies> pumpRandomDevicesPage(
  WidgetTester tester,
  Random random,
) async {
  final AppDependencies dependencies = buildRandomDevicesDependencies(random);
  await pumpDevicesPage(tester, random: random, dependencies: dependencies);
  expect(tester.takeException(), isNull);
  return dependencies;
}

bool isAppServerDown(AppDependencies dependencies) {
  final AppServerStatus status = dependencies.workspaceRepository
      .findAppServerStatus();
  return status.state == AppServerState.unreachable;
}

Finder findBannerText(String bannerTitle, String text) {
  return find.descendant(
    of: find.widgetWithText(NoticeBanner, bannerTitle),
    matching: find.text(text),
  );
}
