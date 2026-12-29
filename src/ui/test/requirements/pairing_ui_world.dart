import 'package:agent_orchestration/data/models/pairing.dart';
import 'package:agent_orchestration/data/qr_code_scanner.dart';
import 'package:agent_orchestration/data/rules/pairing_invitation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../screens/files/files_screen_pumps.dart';
import '../screens/pairing/pairing_code_dependencies.dart';
import '../screens/setup/pairing_code_entry_probe.dart';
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
