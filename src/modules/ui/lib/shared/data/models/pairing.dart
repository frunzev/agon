import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

final class PairingSession {
  const PairingSession({
    required this.code,
    required this.serverAddress,
    required this.expiresAt,
  });

  final String code;
  final String serverAddress;
  final DateTime expiresAt;
}

final class PairingRequest {
  PairingRequest({
    required this.deviceName,
    required this.role,
    required this.keyKind,
    required this.codeUsed,
    required List<String> fingerprintWords,
    required this.link,
    required this.replacedDeviceName,
  }) : fingerprintWords = List<String>.unmodifiable(fingerprintWords);

  final String deviceName;
  final DeviceRole role;
  final HardwareKeyKind keyKind;
  final String codeUsed;
  final List<String> fingerprintWords;
  final RunnerLink? link;
  final String? replacedDeviceName;
}

enum JoinWordsAnswer { match, differ }

final class WaitingJoin {
  WaitingJoin({
    required this.code,
    required List<String> fingerprintWords,
    required this.wordsAnswer,
  }) : fingerprintWords = List<String>.unmodifiable(fingerprintWords);

  final String code;
  final List<String> fingerprintWords;
  final JoinWordsAnswer? wordsAnswer;

  WaitingJoin answered(JoinWordsAnswer answer) {
    return WaitingJoin(
      code: code,
      fingerprintWords: fingerprintWords,
      wordsAnswer: answer,
    );
  }
}

final class PairingOutcome {
  PairingOutcome({
    required this.deviceName,
    required this.role,
    required List<String> workspaceNames,
    required List<String> runnerLabels,
    required this.approverName,
  }) : workspaceNames = List<String>.unmodifiable(workspaceNames),
       runnerLabels = List<String>.unmodifiable(runnerLabels);

  final String deviceName;
  final DeviceRole role;
  final List<String> workspaceNames;
  final List<String> runnerLabels;
  final String? approverName;
}

final class PairingInvitation {
  const PairingInvitation({required this.code, required this.serverAddress});

  final String code;
  final String serverAddress;
}
