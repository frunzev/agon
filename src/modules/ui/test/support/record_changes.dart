import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';

extension ApprovalRequestChanges on ApprovalRequest {
  ApprovalRequest withDecision(SignedDecision signedDecision) {
    return ApprovalRequest(
      id: id,
      runId: runId,
      action: action,
      requestedBy: requestedBy,
      requestedAt: requestedAt,
      decision: signedDecision,
      fingerprint: fingerprint,
    );
  }

  ApprovalRequest asWithdrawn() {
    return ApprovalRequest(
      id: id,
      runId: runId,
      action: action,
      requestedBy: requestedBy,
      requestedAt: requestedAt,
      decision: decision,
      isWithdrawn: true,
      fingerprint: fingerprint,
    );
  }
}

extension ConversationChanges on Conversation {
  Conversation withMessages(List<ChatMessage> nextMessages) {
    return Conversation(
      messages: nextMessages,
      linkLostAt: linkLostAt,
      agentActivity: agentActivity,
    );
  }
}

extension DeviceChanges on Device {
  Device withWorkspaces(List<WorkspaceId> nextWorkspaces) {
    return Device(
      id: id,
      name: name,
      role: role,
      kind: kind,
      keyKind: keyKind,
      signingPublicKey: signingPublicKey,
      sealingPublicKey: sealingPublicKey,
      workspaces: nextWorkspaces,
      workspacesNamedByServer: <WorkspaceId>[
        ...nextWorkspaces,
        for (final WorkspaceId workspaceId in workspacesNamedByServer)
          if (!workspaces.contains(workspaceId)) workspaceId,
      ],
      pairedAt: pairedAt,
      approvedBy: approvedBy,
      lastSeen: lastSeen,
      revoked: revoked,
    );
  }

  Device withRole(DeviceRole nextRole) {
    return Device(
      id: id,
      name: name,
      role: nextRole,
      kind: kind,
      keyKind: keyKind,
      signingPublicKey: signingPublicKey,
      sealingPublicKey: sealingPublicKey,
      workspaces: workspaces,
      workspacesNamedByServer: workspacesNamedByServer,
      pairedAt: pairedAt,
      approvedBy: approvedBy,
      lastSeen: lastSeen,
      revoked: revoked,
    );
  }

  Device asLetInBy(
    DeviceId approverId, {
    required DeviceId id,
    required String name,
  }) {
    return Device(
      id: id,
      name: name,
      role: role,
      kind: kind,
      keyKind: keyKind,
      signingPublicKey: signingPublicKey,
      sealingPublicKey: sealingPublicKey,
      workspaces: workspaces,
      workspacesNamedByServer: workspacesNamedByServer,
      pairedAt: pairedAt,
      approvedBy: approverId,
      lastSeen: lastSeen,
      revoked: revoked,
    );
  }

  Device asRevoked() {
    return Device(
      id: id,
      name: name,
      role: role,
      kind: kind,
      keyKind: keyKind,
      signingPublicKey: signingPublicKey,
      sealingPublicKey: sealingPublicKey,
      workspaces: workspaces,
      workspacesNamedByServer: workspacesNamedByServer,
      pairedAt: pairedAt,
      approvedBy: approvedBy,
      lastSeen: lastSeen,
      revoked: true,
    );
  }
}

extension RunnerChanges on Runner {
  Runner asPaused() {
    return Runner(
      deviceId: deviceId,
      labels: labels,
      slotsTotal: slotsTotal,
      slotsBusy: slotsBusy,
      link: link,
      online: online,
      acceptingNewRuns: false,
      offers: offers,
      allowedHosts: allowedHosts,
      agents: agents,
    );
  }

  Runner asAcceptingNewRuns() {
    return Runner(
      deviceId: deviceId,
      labels: labels,
      slotsTotal: slotsTotal,
      slotsBusy: slotsBusy,
      link: link,
      online: online,
      acceptingNewRuns: true,
      offers: offers,
      allowedHosts: allowedHosts,
      agents: agents,
    );
  }
}

extension TaskChanges on Task {
  Task withStatus(TaskStatus nextStatus) {
    return Task.fromDraft(
      id: id,
      draft: toDraft(),
      schedule: schedule,
      status: nextStatus,
      createdAt: createdAt,
    );
  }
}

extension WorkspaceChanges on Workspace {
  Workspace withName(String nextName) {
    return Workspace(
      id: id,
      name: nextName,
      protectedFiles: protectedFiles,
      approvalPolicy: approvalPolicy,
    );
  }

  Workspace withApprovalPolicy(ApprovalPolicy nextApprovalPolicy) {
    return Workspace(
      id: id,
      name: name,
      protectedFiles: protectedFiles,
      approvalPolicy: nextApprovalPolicy,
    );
  }
}
