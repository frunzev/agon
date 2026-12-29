import 'package:agent_orchestration/agon/agon_stage.dart';
import 'package:agent_orchestration/background/runner_presence.dart';
import 'package:agent_orchestration/background/system_notifications.dart';
import 'package:agent_orchestration/data/agent_choice_store.dart';
import 'package:agent_orchestration/data/agon_placement_store.dart';
import 'package:agent_orchestration/data/agon_progress_store.dart';
import 'package:agent_orchestration/data/appearance_setting.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/qr_code_scanner.dart';
import 'package:agent_orchestration/data/repository/agent_catalog_repository.dart';
import 'package:agent_orchestration/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/data/repository/agon_repository.dart';
import 'package:agent_orchestration/data/repository/approval_repository.dart';
import 'package:agent_orchestration/data/repository/chat_repository.dart';
import 'package:agent_orchestration/data/repository/computer_permission_repository.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/job_repository.dart';
import 'package:agent_orchestration/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/data/repository/person_step_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/data/repository/rule_repository.dart';
import 'package:agent_orchestration/data/repository/runner_repository.dart';
import 'package:agent_orchestration/data/repository/skill_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/repository/terminal_repository.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/desktop/desktop_gate.dart';
import 'package:agent_orchestration/desktop/voice.dart';

final class AppDependencies {
  const AppDependencies({
    required this.clock,
    required this.taskRepository,
    required this.jobRepository,
    required this.chatRepository,
    required this.approvalRepository,
    required this.personStepRepository,
    required this.projectRepository,
    required this.workspaceRepository,
    required this.workflowRepository,
    required this.skillRepository,
    required this.ruleRepository,
    required this.runnerRepository,
    required this.agentCatalogRepository,
    required this.agentLoginRepository,
    required this.networkReachRepository,
    required this.computerPermissionRepository,
    required this.deviceRepository,
    required this.pairingRepository,
    required this.fileRepository,
    required this.terminalRepository,
    required this.requirementReviewRepository,
    required this.agonRepository,
    required this.agonPlacementStore,
    required this.agonProgressStore,
    required this.agentChoiceStore,
    required this.appearanceSetting,
    required this.agonStage,
    required this.qrCodeScanner,
    required this.runnerPresence,
    required this.systemNotifications,
    required this.desktopGate,
    required this.voice,
  });

  final Clock clock;
  final TaskRepository taskRepository;
  final JobRepository jobRepository;
  final ChatRepository chatRepository;
  final ApprovalRepository approvalRepository;
  final PersonStepRepository personStepRepository;
  final ProjectRepository projectRepository;
  final WorkspaceRepository workspaceRepository;
  final WorkflowRepository workflowRepository;
  final SkillRepository skillRepository;
  final RuleRepository ruleRepository;
  final RunnerRepository runnerRepository;
  final AgentCatalogRepository agentCatalogRepository;
  final AgentLoginRepository agentLoginRepository;
  final NetworkReachRepository networkReachRepository;
  final ComputerPermissionRepository computerPermissionRepository;
  final DeviceRepository deviceRepository;
  final PairingRepository pairingRepository;
  final FileRepository fileRepository;
  final TerminalRepository terminalRepository;
  final RequirementReviewRepository requirementReviewRepository;
  final AgonRepository agonRepository;
  final AgonPlacementStore agonPlacementStore;
  final AgonProgressStore agonProgressStore;
  final AgentChoiceStore agentChoiceStore;
  final AppearanceSetting appearanceSetting;
  final AgonStage agonStage;
  final QrCodeScanner qrCodeScanner;
  final RunnerPresence? runnerPresence;
  final SystemNotifications? systemNotifications;
  final DesktopGate? desktopGate;
  final Voice? voice;
}
