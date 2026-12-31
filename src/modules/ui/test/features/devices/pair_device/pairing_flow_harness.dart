import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/node_backed/support/pairing_repository_harness.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_pairing.dart';
import '../../../support/gallery/gallery_workspaces.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';
import 'scripted_pairing_repository.dart';

const SectionRoute devicesRoute = SectionRoute(AppSection.devices);
const int _mostWorkspaces = 6;
const int _fingerprintWordCount = 4;
const List<String> _workspaceWords = <String>['acme', 'lab', 'home', 'ops'];
const List<String> _deviceWords = <String>['mac-mini', 'pixel', 'box'];
const List<String> _fingerprintWords = <String>[
  'maple',
  'orbit',
  'amber',
  'fountain',
  'blossom',
];

bool isButtonEnabled(WidgetTester tester, String label) {
  final AppButton button = tester.widget<AppButton>(
    find.widgetWithText(AppButton, label),
  );
  return button.onPressed != null;
}

typedef PairingPage = ({
  AppNavigation navigation,
  ScriptedPairingRepository pairing,
  AppDependencies dependencies,
});

PairingSession buildLiveSession() {
  return PairingSession(
    code: galleryPairingSession.code,
    serverAddress: galleryPairingSession.serverAddress,
    expiresAt: galleryNow.add(pairingLifetime),
  );
}

Size randomPairingWindow(Random random) {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  return Size(width, pickOne(random, <double>[phoneHeight, desktopHeight]));
}

AppDependencies _shareClock(AppDependencies base, Clock clock) {
  return AppDependencies(
    clock: clock,
    taskRepository: base.taskRepository,
    jobRepository: base.jobRepository,
    chatRepository: base.chatRepository,
    approvalRepository: base.approvalRepository,
    personStepRepository: base.personStepRepository,
    unconfirmedWorkRepository: base.unconfirmedWorkRepository,
    projectRepository: base.projectRepository,
    workspaceRepository: base.workspaceRepository,
    workflowRepository: base.workflowRepository,
    skillRepository: base.skillRepository,
    ruleRepository: base.ruleRepository,
    runnerRepository: base.runnerRepository,
    agentCatalogRepository: base.agentCatalogRepository,
    agentLoginRepository: base.agentLoginRepository,
    networkReachRepository: base.networkReachRepository,
    computerPermissionRepository: base.computerPermissionRepository,
    deviceRepository: base.deviceRepository,
    pairingRepository: base.pairingRepository,
    fileRepository: base.fileRepository,
    terminalRepository: base.terminalRepository,
    requirementReviewRepository: base.requirementReviewRepository,
    agonRepository: base.agonRepository,
    agonPlacementStore: base.agonPlacementStore,
    agonProgressStore: base.agonProgressStore,
    agentChoiceStore: base.agentChoiceStore,
    agonStage: base.agonStage,
    qrCodeScanner: base.qrCodeScanner,
    runnerPresence: base.runnerPresence,
    appearanceSetting: base.appearanceSetting,
    systemNotifications: base.systemNotifications,
    desktopGate: base.desktopGate,
    voice: base.voice,
  );
}

Workspace _buildWorkspace(int index, String word) {
  return Workspace(
    id: WorkspaceId('workspace-$index'),
    name: '$word-$index',
    protectedFiles: const <String>[],
    approvalPolicy: ApprovalPolicy.neverAsk,
  );
}

List<Workspace> randomWorkspaces(Random random) {
  final int count = 1 + random.nextInt(_mostWorkspaces);
  return <Workspace>[
    for (int index = 0; index < count; index += 1)
      _buildWorkspace(index, pickOne(random, _workspaceWords)),
  ];
}

PairingRequest randomPairingRequest(Random random) {
  return PairingRequest(
    deviceName: '${pickOne(random, _deviceWords)}-${random.nextInt(100)}',
    role: pickOne(random, DeviceRole.values),
    keyKind: pickOne(random, HardwareKeyKind.values),
    codeUsed: galleryPairingSession.code,
    fingerprintWords: <String>[
      for (int index = 0; index < _fingerprintWordCount; index += 1)
        pickOne(random, _fingerprintWords),
    ],
    link: pickOne(random, <RunnerLink?>[...RunnerLink.values, null]),
    replacedDeviceName: random.nextBool() ? 'home-pc' : null,
  );
}

Future<PairingPage> openPairingPage(
  WidgetTester tester, {
  required Size size,
  required AppRoute route,
  required PairingSession? session,
  required PairingRequest? request,
}) {
  return _openPage(
    tester,
    size: size,
    route: route,
    session: session,
    request: request,
    workspaces: galleryWorkspaces,
  );
}

Future<PairingPage> openApprovalPage(
  WidgetTester tester, {
  required Size size,
  required PairingRequest? request,
  required List<Workspace> workspaces,
}) {
  return _openPage(
    tester,
    size: size,
    route: const PairingApprovalRoute(),
    session: buildLiveSession(),
    request: request,
    workspaces: workspaces,
  );
}

Future<PairingPage> _openPage(
  WidgetTester tester, {
  required Size size,
  required AppRoute route,
  required PairingSession? session,
  required PairingRequest? request,
  required List<Workspace> workspaces,
}) async {
  final AppDependencies gallery = buildGalleryDependencies();
  final MovableClock clock = MovableClock(galleryNow);
  final ScriptedPairingRepository pairing = ScriptedPairingRepository(
    clock: clock,
    session: session,
    request: request,
    approvedDevice: gallery.deviceRepository.currentDevice(),
  );
  final FakeWorkspaceRepository workspaceRepository = FakeWorkspaceRepository(
    workspaces: workspaces,
    currentWorkspaceId: workspaces.first.id,
    appServerStatus: galleryAppServerStatus,
    appServerGroup: galleryAppServerGroup,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    clock: clock,
  );
  final AppDependencies dependencies = _shareClock(
    replaceRepositories(
      gallery,
      pairingRepository: pairing,
      workspaceRepository: workspaceRepository,
    ),
    clock,
  );
  await tester.pumpWidget(const SizedBox.shrink());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: size,
    route: devicesRoute,
    dependencies: dependencies,
  );
  navigation.openRoute(route);
  await pumpFrames(tester);
  return (
    navigation: navigation,
    pairing: pairing,
    dependencies: dependencies,
  );
}
