import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

final class Workspace {
  Workspace({
    required this.id,
    required this.name,
    required List<String> protectedFiles,
    required this.approvalPolicy,
  }) : protectedFiles = List<String>.unmodifiable(protectedFiles);

  final WorkspaceId id;
  final String name;
  final List<String> protectedFiles;
  final ApprovalPolicy approvalPolicy;
}

enum AppServerState { online, unreachable }

final class AppServerStatus {
  const AppServerStatus({
    required this.address,
    required this.state,
    required this.lastConnectedAt,
    required this.retryInterval,
    this.answeringDevices = const <DeviceId>{},
    this.deviceId,
  });

  final String address;
  final AppServerState state;
  final DateTime? lastConnectedAt;
  final Duration retryInterval;
  final Set<DeviceId> answeringDevices;
  final DeviceId? deviceId;
}
