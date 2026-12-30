import 'package:agent_orchestration/features/main_window/startup/qr_scanner_page.dart';
import 'package:agent_orchestration/shared/data/qr_code_scanner.dart';
import 'package:flutter/material.dart';

final class CameraQrCodeScanner implements QrCodeScanner {
  const CameraQrCodeScanner();

  @override
  Future<String?> scanQrCode(BuildContext context) {
    final NavigatorState navigator = Navigator.of(
      context,
      rootNavigator: true,
    );

    return navigator.push<String>(
      MaterialPageRoute<String>(builder: _buildScannerPage),
    );
  }

  Widget _buildScannerPage(BuildContext context) => const QrScannerPage();
}
