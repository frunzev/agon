import 'dart:async';

import 'package:agent_orchestration/features/devices/connect_devices/api.dart';
import 'package:agent_orchestration/features/devices/pair_device/code_tracking.dart';
import 'package:agent_orchestration/features/devices/pair_device/numbered_list.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_invitation.dart';
import 'package:agent_orchestration/features/devices/pair_device/pairing_qr_code.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/pairing.dart';
import 'package:agent_orchestration/shared/data/repository/pairing_repository.dart';
import 'package:agent_orchestration/shared/data/rules/setup_input_rules.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/presentation/device_text.dart';
import 'package:agent_orchestration/shared/presentation/pairing_text.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:agent_orchestration/shared/widgets/split_layout.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';

const String _cancelLabel = 'Cancel';
const String _showNewCodeLabel = 'Show a new code';

const String _enterCodeStep =
    'Enter this code or scan the QR code. On another network, turn on '
    '"$connectAcrossNetworksLabel" on both devices, then paste the pairing '
    'link.';
const List<String> _newDeviceSteps = <String>[
  'Open the app and choose how the device will be used.',
  _enterCodeStep,
  'Come back here, check four words match, then approve.',
];

class PairingCodeScreen extends StatefulWidget {
  const PairingCodeScreen({
    required this.pairingRepository,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final PairingRepository pairingRepository;
  final Clock clock;
  final AppNavigation navigation;

  @override
  State<PairingCodeScreen> createState() => _PairingCodeScreenState();
}

class _PairingCodeScreenState extends State<PairingCodeScreen> {
  bool _isCancelling = false;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.pairingRepository,
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    return AppPage(
      children: <Widget>[
        PageHeader(
          title: pairDeviceTitle,
          backLink: BackLink(
            label: 'Devices',
            onPressed: widget.navigation.closeRoute,
          ),
          summary: const <TextSegment>[
            TextSegment(
              'Pair it once, then use it in any of your workspaces.',
            ),
          ],
          actions: <Widget>[
            AppButton.secondary(
              label: _cancelLabel,
              onPressed: _isCancelling
                  ? null
                  : () => unawaited(_cancelPairing()),
            ),
          ],
        ),
        SplitLayout(
          start: _buildCodeCard(context),
          end: PageSection(
            title: 'On the new device',
            children: <Widget>[
              const NumberedList(entries: _newDeviceSteps),
              ?_buildRequestState(),
            ],
          ),
        ),
      ],
    );
  }

  Future<void> _cancelPairing() async {
    setState(() => _isCancelling = true);
    final ActionOutcome outcome = await runShowingRefusal(
      context: context,
      title: pairDeviceTitle,
      actionLabel: _cancelLabel,
      action: _cancelShownCode,
    ).whenComplete(_stopCancelling);

    if (outcome == ActionOutcome.done && mounted) {
      widget.navigation.closeRoute();
    }
  }

  void _stopCancelling() {
    if (mounted) {
      setState(() => _isCancelling = false);
    }
  }

  Future<void> _cancelShownCode() async {
    if (widget.pairingRepository.findActiveSession() != null) {
      await widget.pairingRepository.cancelPairing();
    }
  }

  Widget _buildCodeCard(BuildContext context) {
    final PairingSession? session = widget.pairingRepository
        .findActiveSession();
    final List<Widget> cardContent = session == null
        ? _buildExpiredCode()
        : _buildLiveCode(context, session);

    return Container(
      padding: const EdgeInsets.all(AppSpacing.space5),
      decoration: BoxDecoration(
        color: context.colors.raised,
        border: Border.all(color: context.colors.line),
        borderRadius: BorderRadius.circular(AppRadii.panel),
      ),
      child: Column(children: spaceVertically(cardContent, AppSpacing.space3)),
    );
  }

  List<Widget> _buildExpiredCode() {
    return <Widget>[
      const Text('This code expired.'),
      AppButton.primary(
        label: _showNewCodeLabel,
        onPressed: () => unawaited(_showNewCode()),
      ),
    ];
  }

  List<Widget> _buildLiveCode(BuildContext context, PairingSession session) {
    final PairingInvitation invitation = PairingInvitation(
      code: session.code,
      serverAddress: session.serverAddress,
    );

    return <Widget>[
      PairingQrCode(invitation: invitation),
      Semantics(
        label: 'Pairing code ${session.code}',
        excludeSemantics: true,
        child: Text(
          session.code,
          style: AppTextStyles.monospace.copyWith(
            color: context.colors.ink,
            fontSize: AppFontSizes.title,
            fontWeight: AppFontWeights.bold,
            letterSpacing: codeLetterSpacingFor(
              textScaler: MediaQuery.textScalerOf(context),
              fontSize: AppFontSizes.title,
            ),
          ),
        ),
      ),
      StatusLabel(
        text: describeTimeLeft(
          expiresAt: session.expiresAt,
          now: widget.clock.now(),
        ),
        tone: StatusTone.muted,
        icon: AppIconKind.clock,
      ),
      MixedText(<TextSegment>[
        const TextSegment('App server '),
        TextSegment.monospace(describeServerHost(session.serverAddress)),
      ], style: context.textStyles.smallMuted),
      AppButton.secondary(
        label: 'Copy pairing link',
        onPressed: () => unawaited(
          Clipboard.setData(
            ClipboardData(text: encodePairingInvitation(invitation)),
          ),
        ),
      ),
    ];
  }

  Future<void> _showNewCode() {
    return runShowingRefusal(
      context: context,
      title: pairDeviceTitle,
      actionLabel: _showNewCodeLabel,
      action: widget.pairingRepository.startPairing,
    );
  }

  Widget? _buildRequestState() {
    if (widget.pairingRepository.findActiveSession() == null) {
      return null;
    }

    final PairingRequest? request = widget.pairingRepository
        .findPendingRequest();
    if (request == null) {
      return const StatusLabel(
        text: 'Waiting for the new device',
        tone: StatusTone.normal,
        icon: AppIconKind.spinner,
      );
    }

    return Align(
      alignment: Alignment.centerLeft,
      child: AppButton.primary(
        label: 'Check ${request.deviceName}',
        onPressed: () =>
            widget.navigation.openRoute(const PairingApprovalRoute()),
      ),
    );
  }
}
