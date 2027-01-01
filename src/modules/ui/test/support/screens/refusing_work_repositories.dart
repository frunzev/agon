import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:agent_orchestration/shared/data/repository/approval_repository.dart';
import 'package:agent_orchestration/shared/data/repository/chat_repository.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:flutter/foundation.dart';

import 'forwarding_task_repository.dart';
import 'planned_refusal.dart';
import 'planned_refusal_agent_login_repository.dart';

final class RefusingTaskRepository extends ForwardingTaskRepository {
  RefusingTaskRepository({required super.stored, required this.refusal});

  final PlannedRefusal refusal;

  @override
  Future<Task> createTask(TaskDraft draft) {
    return refusal.refuseOr(() => stored.createTask(draft));
  }

  @override
  Future<Run> cancelRun(RunId runId) {
    return refusal.refuseOr(() => stored.cancelRun(runId));
  }
}

final class RefusingChatRepository implements ChatRepository {
  RefusingChatRepository({
    required this.stored,
    required this.refusal,
    PlannedRefusal? fileRefusal,
  }) : fileRefusal = fileRefusal ?? PlannedRefusal();

  final ChatRepository stored;
  final PlannedRefusal refusal;
  final PlannedRefusal fileRefusal;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  Conversation findConversation(RunId runId) {
    return stored.findConversation(runId);
  }

  @override
  Future<ChatMessage> sendMessage(
    RunId runId,
    String text, {
    AgentChoice? choice,
    String? forStep,
  }) {
    return refusal.refuseOr(
      () => stored.sendMessage(runId, text, choice: choice, forStep: forStep),
    );
  }

  @override
  Future<AttachedFile> attachFile(RunId runId, String path) {
    return fileRefusal.refuseOr(() => stored.attachFile(runId, path));
  }

  @override
  Future<Uint8List> readPicture(RunId runId, AttachedFile file) {
    return fileRefusal.refuseOr(() => stored.readPicture(runId, file));
  }
}

final class RefusingApprovalRepository implements ApprovalRepository {
  RefusingApprovalRepository({required this.stored, required this.refusal});

  final ApprovalRepository stored;
  final PlannedRefusal refusal;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  List<ApprovalRequest> listApprovals() => stored.listApprovals();

  @override
  List<ApprovalRequest> listPendingApprovals() {
    return stored.listPendingApprovals();
  }

  @override
  Future<ApprovalRequest> decideApproval(
    ApprovalRequest shown,
    ApprovalDecision decision,
  ) {
    return refusal.refuseOr(() => stored.decideApproval(shown, decision));
  }
}

final class RefusingRunnerRepository implements RunnerRepository {
  RefusingRunnerRepository({required this.stored, required this.refusal});

  final RunnerRepository stored;
  final PlannedRefusal refusal;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  List<Runner> listRunners() => stored.listRunners();

  @override
  Runner findRunner(DeviceId deviceId) => stored.findRunner(deviceId);

  @override
  Future<Runner> pauseRunner(DeviceId deviceId) {
    return refusal.refuseOr(() => stored.pauseRunner(deviceId));
  }

  @override
  Future<Runner> resumeRunner(DeviceId deviceId) {
    return refusal.refuseOr(() => stored.resumeRunner(deviceId));
  }

  @override
  Future<RunnerLink> checkLink(DeviceId deviceId) {
    return refusal.refuseOr(() => stored.checkLink(deviceId));
  }

  @override
  List<PlaceOffer>? findThisDeviceOffers() => stored.findThisDeviceOffers();

  @override
  String? findThisRunnerProblem() => stored.findThisRunnerProblem();

  @override
  Future<void> turnSandboxOn() => refusal.refuseOr(stored.turnSandboxOn);

  @override
  Future<void> turnSandboxOff() => refusal.refuseOr(stored.turnSandboxOff);

  @override
  Future<void> buildRunnerImage() {
    return refusal.refuseOr(stored.buildRunnerImage);
  }
}

final class RefusingAgentLoginRepository
    extends PlannedRefusalAgentLoginRepository {
  RefusingAgentLoginRepository({required this.stored, required this.refusal});

  @override
  final AgentLoginRepository stored;

  @override
  final PlannedRefusal refusal;
}
