import 'dart:async';

import 'package:agent_orchestration/features/devices/connect_devices/api.dart';
import 'package:agent_orchestration/features/devices/pair_device/code_tracking.dart';
import 'package:agent_orchestration/features/devices/pair_device/join_words_panel.dart';
import 'package:agent_orchestration/features/devices/pair_device/labelled_text_field.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_code_controller.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_invitation.dart';
import 'package:agent_orchestration/features/devices/pair_device/server_hosting.dart';
import 'package:agent_orchestration/features/devices/pair_device/setup_panel.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/qr_code_scanner.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/material.dart';

const String noOtherDevicesText =
    'No other devices yet? Make this computer the server, then pair your '
    'other devices with it.';
const String makeThisComputerTheServerLabel = 'Make this computer the server';
const String continuingJoinText =
    'The pairing you started earlier still waits for your other device. To '
    'start over, enter a new code.';
const String _codeHint =
    'Dashes and spaces are optional. On another network, turn on '
    '"$connectAcrossNetworksLabel", then paste the pairing link.';
const double _codeLineHeight = 1.3;

class PairingCodeEntryScreen extends StatefulWidget {
  const PairingCodeEntryScreen({
    required this.role,
    required this.deviceKind,
    required this.deviceName,
    required this.scanner,
    required this.hostAppServer,
    required this.pairingRepository,
    required this.networkReachRepository,
    required this.navigation,
    this.continuesSavedJoin = false,
    super.key,
  });

  final DeviceRole role;
  final bool continuesSavedJoin;
  final String deviceKind;
  final String deviceName;
  final QrCodeScanner? scanner;
  final HostAppServer? hostAppServer;
  final PairingRepository pairingRepository;
  final NetworkReachRepository networkReachRepository;
  final AppNavigation navigation;

  @override
  State<PairingCodeEntryScreen> createState() =>
      _PairingCodeEntryScreenState();
}

class _PairingCodeEntryScreenState extends State<PairingCodeEntryScreen> {
  final PairingCodeController _codeController = PairingCodeController();
  String? _linkedServerAddress;
  String? _codeProblem;
  String? _hostingProblem;
  bool _isBusy = false;
  bool _isContinuing = false;

  @override
  void initState() {
    super.initState();
    if (widget.continuesSavedJoin) {
      _isContinuing = true;
      unawaited(_continueSavedJoin());
    }
  }

  @override
  void dispose() {
    _codeController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.pairingRepository,
      builder: _buildPanel,
    );
  }

  Widget _buildPanel(BuildContext context, Widget? _) {
    final WaitingJoin? waitingJoin = widget.pairingRepository
        .findWaitingJoin();
    if (waitingJoin == null) {
      return _buildCodePanel(context);
    }
    return JoinWordsPanel(
      waitingJoin: waitingJoin,
      deviceKind: widget.deviceKind,
      onAnswer: widget.pairingRepository.answerJoinWords,
    );
  }

  Widget _buildCodePanel(BuildContext context) {
    final QrCodeScanner? scanner = widget.scanner;
    final HostAppServer? hostAppServer = widget.hostAppServer;
    final String? hostingProblem = _hostingProblem;
    final TextStyle codeInputStyle = AppTextStyles.monospace.copyWith(
      fontSize: AppFontSizes.title,
      height: _codeLineHeight,
      letterSpacing: codeLetterSpacingFor(
        textScaler: MediaQuery.textScalerOf(context),
        fontSize: AppFontSizes.title,
      ),
    );

    return SetupPanel(
      step: 'Step 2 of 2',
      title: 'Enter the pairing code',
      children: <Widget>[
        Text(
          'On a device you already use, open Devices, then Pair a device. '
          'It shows a code that works for 5 minutes.',
          style: context.textStyles.bodyMuted,
        ),
        if (_isContinuing)
          Text(continuingJoinText, style: context.textStyles.bodyMuted),
        LabelledTextField(
          label: 'Pairing code',
          hint: _codeHint,
          controller: _codeController,
          problem: _codeProblem,
          onChanged: _readEnteredText,
          style: codeInputStyle,
          textAlign: TextAlign.center,
        ),
        NetworkReachSwitch(
          networkReachRepository: widget.networkReachRepository,
        ),
        SetupActions(
          children: <Widget>[
            AppButton.primary(
              label: 'Pair this ${widget.deviceKind}',
              onPressed: _isBusy ? null : () => unawaited(_join()),
            ),
            if (scanner != null)
              AppButton.secondary(
                label: 'Scan QR code',
                onPressed: () => unawaited(_scan(scanner)),
              ),
            if (hostAppServer != null)
              AppButton.secondary(
                label: makeThisComputerTheServerLabel,
                onPressed: _isBusy
                    ? null
                    : () => unawaited(_host(hostAppServer)),
              ),
          ],
        ),
        if (hostAppServer != null)
          Text(noOtherDevicesText, style: context.textStyles.smallMuted),
        if (hostingProblem != null)
          Text(hostingProblem, style: context.textStyles.smallMuted),
      ],
    );
  }

  Future<void> _scan(QrCodeScanner scanner) async {
    final String? scannedText = await scanner.scanQrCode(context);
    if (scannedText != null) {
      _fillInFromLink(scannedText);
    }
  }

  void _readEnteredText(String text) {
    if (isPairingLink(text)) {
      _codeController.clear();
      _fillInFromLink(text);
      return;
    }

    setState(() {
      _linkedServerAddress = null;
      _codeProblem = null;
    });
  }

  void _fillInFromLink(String link) {
    final PairingInvitation invitation;
    try {
      invitation = decodePairingInvitation(link);
    } on FormatException catch (problem) {
      setState(() => _codeProblem = problem.message);
      return;
    }

    setState(() {
      _codeController.text = invitation.code;
      _linkedServerAddress = invitation.serverAddress;
      _codeProblem = null;
    });
  }

  Future<void> _continueSavedJoin() async {
    PairingOutcome? outcome;
    String? problem;
    try {
      outcome = await widget.pairingRepository.continueSavedJoin();
    } on Object catch (caught) {
      problem = describeProblemForPeople(caught);
      if (problem == null) {
        rethrow;
      }
    }
    if (outcome != null) {
      widget.navigation.replaceRoute(PairingDoneRoute(outcome));
    } else if (mounted) {
      setState(() {
        _isContinuing = false;
        _codeProblem = problem ?? _codeProblem;
      });
    }
  }

  Future<void> _join() async {
    if (_isBusy) {
      return;
    }

    final String code = _codeController.text;
    final String? codeProblem = describePairingCodeProblem(code);
    setState(() => _codeProblem = codeProblem);
    if (codeProblem != null) {
      return;
    }

    final PairingOutcome? outcome = await _runBusy(
      () => widget.pairingRepository.joinWithCode(
        serverAddress: _linkedServerAddress,
        code: code,
        deviceName: widget.deviceName,
        role: widget.role,
      ),
      showProblem: (String explanation) => _codeProblem = explanation,
    );
    if (outcome != null) {
      widget.navigation.replaceRoute(PairingDoneRoute(outcome));
    }
  }

  Future<void> _host(HostAppServer hostAppServer) async {
    if (_isBusy) {
      return;
    }

    final PairingOutcome? outcome = await _runBusy(
      hostAppServer,
      showProblem: (String explanation) => _hostingProblem = explanation,
    );
    if (outcome != null) {
      widget.navigation.replaceRoute(PairingDoneRoute(outcome));
    }
  }

  Future<PairingOutcome?> _runBusy(
    Future<PairingOutcome> Function() pairing, {
    required void Function(String explanation) showProblem,
  }) async {
    setState(() {
      _isBusy = true;
      _hostingProblem = null;
    });
    try {
      return await pairing();
    } on Object catch (problem) {
      final String? explanation = describeProblemForPeople(problem);
      if (explanation == null) {
        rethrow;
      }
      if (mounted) {
        setState(() => showProblem(explanation));
      }
      return null;
    } finally {
      if (mounted) {
        setState(() => _isBusy = false);
      }
    }
  }
}
