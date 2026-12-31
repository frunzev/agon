import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/background/runner_presence.dart';
import 'package:agent_orchestration/shared/background/system_notifications.dart';
import 'package:agent_orchestration/shared/data/agent_choice_store.dart';
import 'package:agent_orchestration/shared/data/agon_placement_store.dart';
import 'package:agent_orchestration/shared/data/agon_progress_store.dart';
import 'package:agent_orchestration/shared/data/appearance_setting.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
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
import 'package:agent_orchestration/shared/data/repository/requirement_review_repository.dart';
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

final class AppDependencies {
  const AppDependencies({
    required this.clock,
    required this.taskRepository,
    required this.jobRepository,
    required this.chatRepository,
    required this.approvalRepository,
    required this.personStepRepository,
    required this.unconfirmedWorkRepository,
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
  final UnconfirmedWorkRepository unconfirmedWorkRepository;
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
