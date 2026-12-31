import 'package:agent_orchestration/app.dart';
import 'package:agent_orchestration/features/main_window/notices/app_notice_card.dart';
import 'package:agent_orchestration/features/main_window/windows/run_window_opener.dart';
import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/qr_code_scanner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_catalog_repository.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/data/repository/approval_repository.dart';
import 'package:agent_orchestration/shared/data/repository/chat_repository.dart';
import 'package:agent_orchestration/shared/data/repository/computer_permission_repository.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/file_repository.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/repository/person_step_repository.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/rule_repository.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/repository/skill_repository.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/terminal_repository.dart';
import 'package:agent_orchestration/shared/data/repository/unconfirmed_work_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';
import 'package:agent_orchestration/shared/desktop/voice.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'fakes.dart';
import 'fixed_clock.dart';
import 'gallery/gallery_identifiers.dart';
import 'gallery/gallery_moments.dart';
import 'widget_harness.dart';

const Size phoneSize = Size(phoneWidth, phoneHeight);
const Size desktopSize = Size(desktopWidth, desktopHeight);
const Duration settleTime = Duration(milliseconds: 600);

const TargetPlatformVariant onPhoneAndDesktop = TargetPlatformVariant(
  <TargetPlatform>{phonePlatform, desktopPlatform},
);

Size windowSizeOn(TargetPlatform platform) {
  if (LayoutDensity.forPlatform(platform).isTouch) {
    return phoneSize;
  }
  return desktopSize;
}

ChatRepository _chooseChatRepository({
  required AppDependencies base,
  required TaskRepository? taskRepository,
  required ChatRepository? chatRepository,
}) {
  if (chatRepository != null) {
    return chatRepository;
  }
  if (taskRepository == null) {
    return base.chatRepository;
  }
  return FakeChatRepository(
    conversations: const <RunId, Conversation>{},
    taskRepository: taskRepository,
    clock: base.clock,
  );
}

AppDependencies replaceRepositories(
  AppDependencies base, {
  Clock? clock,
  TaskRepository? taskRepository,
  JobRepository? jobRepository,
  ChatRepository? chatRepository,
  ApprovalRepository? approvalRepository,
  PersonStepRepository? personStepRepository,
  UnconfirmedWorkRepository? unconfirmedWorkRepository,
  ProjectRepository? projectRepository,
  WorkspaceRepository? workspaceRepository,
  WorkflowRepository? workflowRepository,
  SkillRepository? skillRepository,
  RuleRepository? ruleRepository,
  PairingRepository? pairingRepository,
  FileRepository? fileRepository,
  TerminalRepository? terminalRepository,
  DeviceRepository? deviceRepository,
  RunnerRepository? runnerRepository,
  AgentCatalogRepository? agentCatalogRepository,
  AgentLoginRepository? agentLoginRepository,
  NetworkReachRepository? networkReachRepository,
  ComputerPermissionRepository? computerPermissionRepository,
  AgonRepository? agonRepository,
  QrCodeScanner? qrCodeScanner,
  RunnerPresence? runnerPresence,
  AppearanceSetting? appearanceSetting,
  SystemNotifications? systemNotifications,
  DesktopGate? desktopGate,
  Voice? voice,
}) {
  return AppDependencies(
    clock: clock ?? base.clock,
    taskRepository: taskRepository ?? base.taskRepository,
    jobRepository: jobRepository ?? base.jobRepository,
    chatRepository: _chooseChatRepository(
      base: base,
      taskRepository: taskRepository,
      chatRepository: chatRepository,
    ),
    approvalRepository: approvalRepository ?? base.approvalRepository,
    personStepRepository: personStepRepository ?? base.personStepRepository,
    unconfirmedWorkRepository:
        unconfirmedWorkRepository ?? base.unconfirmedWorkRepository,
    projectRepository: projectRepository ?? base.projectRepository,
    workspaceRepository: workspaceRepository ?? base.workspaceRepository,
    workflowRepository: workflowRepository ?? base.workflowRepository,
    skillRepository: skillRepository ?? base.skillRepository,
    ruleRepository: ruleRepository ?? base.ruleRepository,
    runnerRepository: runnerRepository ?? base.runnerRepository,
    agentCatalogRepository:
        agentCatalogRepository ?? base.agentCatalogRepository,
    agentLoginRepository: agentLoginRepository ?? base.agentLoginRepository,
    networkReachRepository:
        networkReachRepository ?? base.networkReachRepository,
    computerPermissionRepository:
        computerPermissionRepository ?? base.computerPermissionRepository,
    deviceRepository: deviceRepository ?? base.deviceRepository,
    pairingRepository: pairingRepository ?? base.pairingRepository,
    fileRepository: fileRepository ?? base.fileRepository,
    terminalRepository: terminalRepository ?? base.terminalRepository,
    requirementReviewRepository: base.requirementReviewRepository,
    agonRepository: agonRepository ?? base.agonRepository,
    agonPlacementStore: base.agonPlacementStore,
    agonProgressStore: base.agonProgressStore,
    agentChoiceStore: base.agentChoiceStore,
    agonStage: base.agonStage,
    qrCodeScanner: qrCodeScanner ?? base.qrCodeScanner,
    runnerPresence: runnerPresence ?? base.runnerPresence,
    appearanceSetting: appearanceSetting ?? base.appearanceSetting,
    systemNotifications: systemNotifications ?? base.systemNotifications,
    desktopGate: desktopGate ?? base.desktopGate,
    voice: voice ?? base.voice,
  );
}

AppDependencies buildDependenciesWithoutTasks() {
  final AppDependencies base = buildGalleryDependencies();

  return replaceRepositories(
    base,
    taskRepository: FakeTaskRepository(
      tasks: const <Task>[],
      runs: const <Run>[],
      clock: base.clock,
      currentDeviceId: GalleryDeviceIds.airLaptop,
      workflowRepository: base.workflowRepository as FakeWorkflowRepository,
    ),
    approvalRepository: FakeApprovalRepository(
      approvals: const <ApprovalRequest>[],
    ),
  );
}

AppDependencies buildDependenciesWithConversation(
  Conversation conversation, {
  required RunId runId,
}) {
  final AppDependencies base = buildGalleryDependencies();
  final Clock clock = FixedClock(galleryNow);

  return replaceRepositories(
    base,
    chatRepository: FakeChatRepository(
      conversations: <RunId, Conversation>{runId: conversation},
      taskRepository: base.taskRepository,
      clock: clock,
    ),
    approvalRepository: FakeApprovalRepository(
      approvals: const <ApprovalRequest>[],
    ),
  );
}

Future<AppNavigation> pumpApp(
  WidgetTester tester, {
  required Size size,
  required AppRoute route,
  required AppDependencies dependencies,
  RunWindowOpener? runWindowOpener,
}) async {
  final AppNavigation navigation = await pumpAppWithNotices(
    tester,
    size: size,
    route: route,
    dependencies: dependencies,
    runWindowOpener: runWindowOpener,
  );
  await closeShownNotices(tester);
  return navigation;
}

Future<void> closeShownNotices(WidgetTester tester) async {
  final Finder closeButtons = find.byWidgetPredicate(
    (Widget widget) =>
        widget is AppIconButton && widget.label == closeNoticeLabel,
  );
  while (closeButtons.evaluate().isNotEmpty) {
    tester.widget<AppIconButton>(closeButtons.first).onPressed!();
    await tester.pump();
  }
}

Future<AppNavigation> pumpAppWithNotices(
  WidgetTester tester, {
  required Size size,
  required AppRoute route,
  required AppDependencies dependencies,
  RunWindowOpener? runWindowOpener,
}) async {
  final AppNavigation navigation = AppNavigation(initialRoute: route);
  useViewSize(tester, size);
  await tester.pumpWidget(
    AgentOrchestrationApp(
      dependencies: dependencies,
      navigation: navigation,
      messengerKey: GlobalKey<ScaffoldMessengerState>(),
      runWindowOpener: runWindowOpener,
    ),
  );
  await tester.pump();
  await tester.pump(settleTime);
  return navigation;
}

Future<void> pumpFrames(WidgetTester tester) async {
  await tester.pump();
  await tester.pump(settleTime);
  await tester.pump(settleTime);
}
