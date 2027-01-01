import 'package:agent_orchestration/features/devices/pair_device/pairing_invitation.dart';
import 'package:agent_orchestration/features/main_window/startup/first_setup_route.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/qr_code_scanner.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/devices/pair_device/pairing_code_dependencies.dart';
import '../features/devices/pair_device/pairing_code_entry_probe.dart';
import '../features/projects/browse_files/files_screen_pumps.dart';
import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/gallery/gallery_pairing.dart';
import '../support/recording_pairing_repository.dart';
import 'gherkin/scenario_running.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';

typedef PairingUiStep = StepDefinition<PairingUiWorld>;

final class HeldUpQrCode implements QrCodeScanner {
  String? text;

  @override
  Future<String?> scanQrCode(BuildContext context) async => text;
}

final class PairingUiWorld implements PageUiWorld {
  PairingUiWorld({required WidgetTester tester})
    : app = MainAgentUiWorld(tester: tester) {
    app.replaceDependencies(
      replaceRepositories(app.dependencies, qrCodeScanner: _heldUpQrCode),
    );
  }

  @override
  final MainAgentUiWorld app;
  final HeldUpQrCode _heldUpQrCode = HeldUpQrCode();
  final RecordingPairingRepository joining = RecordingPairingRepository(
    hostingProblem: null,
  );
  List<Object?> _copiedTexts = <Object?>[];

  WidgetTester get tester => app.tester;

  Future<void> askForPairingCode() async {
    app.replaceDependencies(
      replaceRepositories(app.dependencies, pairingRepository: joining),
    );
    await app.openApp(const SetupRoleRoute());
    await pressOn(tester, findPressable('Continue'));
  }

  Future<void> openAgainWhileItWaits() async {
    app.windowSize = phoneSize;
    app.replaceDependencies(
      replaceRepositories(app.dependencies, pairingRepository: joining),
    );
    await app.openApp(
      chooseFirstSetupRoute(
        TargetPlatform.android,
        savedJoin: const PendingJoin(
          joinId: 'join-1',
          displayCode: '7QX3M-D4F7K',
          role: DeviceRole.client,
        ),
      ),
    );
  }

  Future<void> showPairingCode(
    PairingInvitation invitation, {
    required Duration age,
  }) async {
    _copiedTexts = recordClipboardTexts(tester);
    app.replaceDependencies(
      buildPairingCodeDependencies(
        session: PairingSession(
          code: invitation.code,
          serverAddress: invitation.serverAddress,
          expiresAt: galleryPairingSession.expiresAt,
        ),
        request: null,
        elapsed: age,
      ),
    );
    await app.openApp(const PairingCodeRoute());
  }

  PairingInvitation readCopiedInvitation() {
    return decodePairingInvitation(_copiedTexts.single! as String);
  }

  Future<void> scan(String qrCodeText) async {
    _heldUpQrCode.text = qrCodeText;
    await pressOn(tester, findPressable('Scan QR code'));
  }

  String readFilledCode() {
    final TextField field = tester.widget(findFieldInput(pairingCodeLabel));
    return field.controller!.text;
  }
}
