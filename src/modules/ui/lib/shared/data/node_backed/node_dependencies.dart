import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/agent_choice_store.dart';
import 'package:agent_orchestration/shared/data/agon_placement_store.dart';
import 'package:agent_orchestration/shared/data/agon_progress_store.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/qr_code_scanner.dart';
import 'package:agent_orchestration/shared/data/repository/chat_repository.dart';
import 'package:agent_orchestration/shared/data/workspace_choice_store.dart';
import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';
import 'package:agent_orchestration/shared/desktop/voice.dart';

const Duration _serverRetryInterval = Duration(seconds: 30);
const Duration _pairingPollInterval = Duration(seconds: 2);
const Duration _livePollInterval = Duration(seconds: 1);
const Duration _loginTerminalPollInterval = Duration(milliseconds: 300);

final class NodeDependencies {
  const NodeDependencies({required this.app, required this.synchronization});

  final AppDependencies app;
  final NodeSynchronization synchronization;
}

NodeDependencies buildNodeDependencies({
  required NodeCommandChannel channel,
  required Clock clock,
  required QrCodeScanner qrCodeScanner,
  required WorkspaceChoiceStore workspaceChoiceStore,
  required AgonPlacementStore agonPlacementStore,
  required AgonProgressStore agonProgressStore,
  required AgentChoiceStore agentChoiceStore,
  required AppearanceSetting appearanceSetting,
  required RunnerPresence? runnerPresence,
  required SystemNotifications? systemNotifications,
  required DesktopGate? desktopGate,
  required Voice? voice,
}) {
  final NodeBackedWorkspaceRepository workspaceRepository =
      NodeBackedWorkspaceRepository(
        channel: channel,
        clock: clock,
        retryInterval: _serverRetryInterval,
        choiceStore: workspaceChoiceStore,
      );
  final NodeBackedProjectRepository projectRepository =
      NodeBackedProjectRepository(
        channel: channel,
        workspaceRepository: workspaceRepository,
      );
  final NodeBackedWorkflowRepository workflowRepository =
      NodeBackedWorkflowRepository(
        channel: channel,
        workspaceRepository: workspaceRepository,
      );
  final NodeBackedSkillRepository skillRepository = NodeBackedSkillRepository(
    channel: channel,
    workspaceRepository: workspaceRepository,
  );
  final NodeBackedRuleRepository ruleRepository = NodeBackedRuleRepository(
    channel: channel,
    workspaceRepository: workspaceRepository,
  );
  final NodeBackedDeviceRepository deviceRepository =
      NodeBackedDeviceRepository(channel: channel);
  final NodeBackedJobRepository jobRepository = NodeBackedJobRepository(
    channel: channel,
    workspaceRepository: workspaceRepository,
    clock: clock,
  );
  final NodeBackedTaskRepository taskRepository = NodeBackedTaskRepository(
    channel: channel,
    workspaceRepository: workspaceRepository,
    livePollInterval: _livePollInterval,
    jobRepository: jobRepository,
    clock: clock,
  );
  final NodeBackedRunnerRepository runnerRepository =
      NodeBackedRunnerRepository(
        channel: channel,
        workspaceRepository: workspaceRepository,
      );
  final NodeBackedApprovalRepository approvalRepository =
      NodeBackedApprovalRepository(channel: channel);
  final NodeBackedPersonStepRepository personStepRepository =
      NodeBackedPersonStepRepository(channel: channel);
  final NodeBackedUnconfirmedWorkRepository unconfirmedWorkRepository =
      NodeBackedUnconfirmedWorkRepository(channel: channel);

  final NodeBackedAgentCatalogRepository agentCatalogRepository =
      NodeBackedAgentCatalogRepository(channel: channel);

  final ChatRepository chatRepository = NodeBackedChatRepository(
    channel: channel,
    runSource: taskRepository,
    projectRepository: projectRepository,
  );
  final List<NodeSynchronized> accountRepositories = <NodeSynchronized>[
    workspaceRepository,
    deviceRepository,
    projectRepository,
    workflowRepository,
    skillRepository,
    ruleRepository,
    taskRepository,
    jobRepository,
    runnerRepository,
    approvalRepository,
    personStepRepository,
    unconfirmedWorkRepository,
  ];
  final NodeBackedAgonRepository agonRepository = NodeBackedAgonRepository(
    channel: channel,
    taskRepository: taskRepository,
    workspaceRepository: workspaceRepository,
    workspaceContents: accountRepositories,
  );

  final AppDependencies app = AppDependencies(
    clock: clock,
    taskRepository: taskRepository,
    jobRepository: jobRepository,
    chatRepository: chatRepository,
    approvalRepository: approvalRepository,
    personStepRepository: personStepRepository,
    unconfirmedWorkRepository: unconfirmedWorkRepository,
    projectRepository: projectRepository,
    workspaceRepository: workspaceRepository,
    workflowRepository: workflowRepository,
    skillRepository: skillRepository,
    ruleRepository: ruleRepository,
    runnerRepository: runnerRepository,
    agentCatalogRepository: agentCatalogRepository,
    agentLoginRepository: NodeBackedAgentLoginRepository(
      channel: channel,
      pollInterval: _loginTerminalPollInterval,
    ),
    networkReachRepository: NodeBackedNetworkReachRepository(channel: channel),
    computerPermissionRepository: NodeBackedComputerPermissionRepository(
      channel: channel,
    ),
    deviceRepository: deviceRepository,
    pairingRepository: NodeBackedPairingRepository(
      channel: channel,
      clock: clock,
      pollInterval: _pairingPollInterval,
    ),
    fileRepository: NodeBackedFileRepository(channel: channel),
    terminalRepository: NodeBackedTerminalRepository(channel: channel),
    requirementReviewRepository: NodeBackedRequirementReviewRepository(
      channel: channel,
    ),
    agonRepository: agonRepository,
    agonPlacementStore: agonPlacementStore,
    agonProgressStore: agonProgressStore,
    agentChoiceStore: agentChoiceStore,
    appearanceSetting: appearanceSetting,
    agonStage: AgonStage(),
    qrCodeScanner: qrCodeScanner,
    runnerPresence: runnerPresence,
    systemNotifications: systemNotifications,
    desktopGate: desktopGate,
    voice: voice,
  );
  final NodeSynchronization synchronization = NodeSynchronization(
    channel: channel,
    repositoriesInLoadOrder: <NodeSynchronized>[
      ...accountRepositories,
      agonRepository,
      agentCatalogRepository,
    ],
    retryDelay: _serverRetryInterval,
    recheckAppServer: workspaceRepository.retryAppServer,
  );
  return NodeDependencies(app: app, synchronization: synchronization);
}
