import 'package:agent_orchestration/features/main_window/startup/camera_qr_code_scanner.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agon_action.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

import '../fakes.dart';
import '../fixed_clock.dart';
import '../gallery/gallery_agent_catalog.dart';
import '../gallery/gallery_approvals.dart';
import '../gallery/gallery_chat.dart';
import '../gallery/gallery_devices.dart';
import '../gallery/gallery_files.dart';
import '../gallery/gallery_identifiers.dart';
import '../gallery/gallery_library.dart';
import '../gallery/gallery_moments.dart';
import '../gallery/gallery_pairing.dart';
import '../gallery/gallery_runners.dart';
import '../gallery/gallery_runs.dart';
import '../gallery/gallery_tasks.dart';
import '../gallery/gallery_terminals.dart';
import '../gallery/gallery_workflows.dart';
import '../gallery/gallery_workspaces.dart';
import 'fake_task_work.dart';
import 'fake_workspace_contents.dart';

const String _galleryAnswer = 'This is the gallery, so I change nothing here.';

FakeWorkflowRepository _buildWorkflowRepository({
  required Clock clock,
  required FakeWorkspaceRepository workspaceRepository,
}) {
  return FakeWorkflowRepository(
    workflows: galleryWorkflows,
    changes: galleryWorkflowChanges,
    clock: clock,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    workspaceRepository: workspaceRepository,
  );
}

FakeApprovalRepository _buildApprovalRepository() {
  return FakeApprovalRepository(
    approvals: <ApprovalRequest>[
      ...galleryApprovals,
      galleryDeniedPushApproval,
    ],
  );
}

FakeWorkspaceRepository _buildWorkspaceRepository(Clock clock) {
  return FakeWorkspaceRepository(
    workspaces: galleryWorkspaces,
    currentWorkspaceId: GalleryWorkspaceIds.acme,
    appServerStatus: galleryAppServerStatus,
    appServerGroup: galleryAppServerGroup,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    clock: clock,
  );
}

AppDependencies buildGalleryDependencies() {
  final Clock clock = FixedClock(galleryNow);
  final FakeApprovalRepository approvalRepository = _buildApprovalRepository();
  final FakeWorkspaceRepository workspaceRepository =
      _buildWorkspaceRepository(clock);
  final FakeWorkflowRepository workflowRepository = _buildWorkflowRepository(
    clock: clock,
    workspaceRepository: workspaceRepository,
  );

  final FakeDeviceRepository deviceRepository = FakeDeviceRepository(
    devices: galleryDevices,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    peerAddressProblem: null,
    gitlessFolderPaths: const <String>{},
  );

  final FakeTaskRepository taskRepository = FakeTaskRepository(
    tasks: <Task>[...galleryTasks, ...galleryJobs],
    runs: galleryRuns,
    clock: clock,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    workflowRepository: workflowRepository,
  );
  taskRepository.linkedApprovalRepository = approvalRepository;
  final FakeJobRepository jobRepository = FakeJobRepository(
    taskRepository: taskRepository,
    clock: clock,
  );
  final FakeTaskWork taskWork = FakeTaskWork(taskRepository: taskRepository);
  workflowRepository.linkWork(
    taskWork: taskWork,
    approvalRepository: approvalRepository,
  );

  final FakeProjectRepository projectRepository = FakeProjectRepository(
    projects: galleryProjects,
    taskWork: taskWork,
  );
  projectRepository.linkedDeviceRepository = deviceRepository;
  taskRepository.linkPlaces((
    workspaceRepository: workspaceRepository,
    projectRepository: projectRepository,
  ));
  final FakeSkillRepository skillRepository = FakeSkillRepository(
    skills: gallerySkills,
    clock: clock,
    workspaceRepository: workspaceRepository,
  );
  skillRepository.linkedTaskRepository = taskRepository;
  final FakeRuleRepository ruleRepository = FakeRuleRepository(
    rules: galleryRules,
    clock: clock,
    workspaceRepository: workspaceRepository,
  );
  projectRepository.linkLibrary(
    skillRepository: skillRepository,
    ruleRepository: ruleRepository,
  );
  workspaceRepository.linkedContents = FakeWorkspaceContents(
    projectRepository: projectRepository,
    taskWork: taskWork,
    skillRepository: skillRepository,
    ruleRepository: ruleRepository,
    workflowRepository: workflowRepository,
    deviceRepository: deviceRepository,
  );

  final FakeChatRepository chatRepository = FakeChatRepository(
    conversations: <RunId, Conversation>{
      GalleryRunIds.release42: galleryConversationAwaitingApproval,
    },
    taskRepository: taskRepository,
    clock: clock,
  );

  return AppDependencies(
    clock: clock,
    taskRepository: taskRepository,
    jobRepository: jobRepository,
    chatRepository: chatRepository,
    approvalRepository: approvalRepository,
    personStepRepository: FakePersonStepRepository(
      openSteps: const <OpenPersonStep>[],
      taskRepository: taskRepository,
    ),
    unconfirmedWorkRepository: FakeUnconfirmedWorkRepository(),
    projectRepository: projectRepository,
    workspaceRepository: workspaceRepository,
    workflowRepository: workflowRepository,
    skillRepository: skillRepository,
    ruleRepository: ruleRepository,
    runnerRepository: FakeRunnerRepository(
      runners: galleryRunners,
      deviceRepository: deviceRepository,
      workspaceRepository: workspaceRepository,
      thisDeviceOffers: null,
      thisRunnerProblem: null,
    ),
    agentCatalogRepository: FakeAgentCatalogRepository(
      catalog: galleryAgentCatalog,
    ),
    networkReachRepository: FakeNetworkReachRepository(
      savedReach: NetworkReach.anyNetwork,
    ),
    computerPermissionRepository: FakeComputerPermissionRepository(),
    agentLoginRepository: FakeAgentLoginRepository(
      status: const AgentLoginStatus(
        claudeLogin: AgentLoginState.loggedIn,
        codexLogin: AgentLoginState.loggedIn,
        geminiLogin: AgentLoginState.notInstalled,
        containerCredential: null,
      ),
    ),
    deviceRepository: deviceRepository,
    pairingRepository: FakePairingRepository(
      session: galleryPairingSession,
      request: galleryPairingRequest,
      clock: clock,
      deviceRepository: deviceRepository,
      joinOutcome: galleryPairingOutcome,
    ),
    fileRepository: FakeFileRepository(
      sources: galleryFileSources,
      files: galleryRepositoryFiles,
    ),
    terminalRepository: FakeTerminalRepository(
      homeLines: galleryHomeTerminalLines,
      taskLines: galleryTaskTerminalLines,
    ),
    requirementReviewRepository: FakeRequirementReviewRepository(),
    agonRepository: FakeAgonRepository(
      clock: clock,
      answer: (String _) => _galleryAnswer,
      lookUp: (AgonAction _) async => null,
      chatRepository: chatRepository,
      workspaceRepository: workspaceRepository,
    ),
    agonPlacementStore: FakeAgonPlacementStore(),
    agonProgressStore: FakeAgonProgressStore(),
    agentChoiceStore: FakeAgentChoiceStore(),
    appearanceSetting: AppearanceSetting(FakeAppearanceStore()),
    agonStage: AgonStage(),
    qrCodeScanner: const CameraQrCodeScanner(),
    runnerPresence: null,
    systemNotifications: null,
    desktopGate: null,
    voice: null,
  );
}
