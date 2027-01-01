import 'dart:async';

import 'package:agent_orchestration/features/agents/connect_agent/agent_login_text.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/blinking_cursor.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:flutter/material.dart';

const String _enterKey = '\r';

class LoginTerminalPanel extends StatefulWidget {
  const LoginTerminalPanel({
    required this.terminal,
    required this.onType,
    required this.onClose,
    super.key,
  });

  final LoginTerminal terminal;
  final Future<ActionOutcome> Function(String keys) onType;
  final VoidCallback onClose;

  @override
  State<LoginTerminalPanel> createState() => _LoginTerminalPanelState();
}

class _LoginTerminalPanelState extends State<LoginTerminalPanel> {
  final TextEditingController _keysController = TextEditingController();

  @override
  void dispose() {
    _keysController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final bool isRunning = widget.terminal.state == LoginTerminalState.running;

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: spaceVertically(<Widget>[
        _buildScreen(isRunning),
        if (isRunning) _buildKeysRow(),
        if (isRunning)
          Text(
            describeTerminalHint(widget.terminal.agent),
            style: context.textStyles.smallMuted,
          ),
        Wrap(
          children: <Widget>[
            AppButton.secondary(label: closeLabel, onPressed: widget.onClose),
          ],
        ),
      ], AppSpacing.space3),
    );
  }

  Widget _buildScreen(bool isRunning) {
    final List<String> lines = widget.terminal.lines;
    final String? problem = widget.terminal.problem;
    final List<Widget> shownLines = <Widget>[
      _TerminalLine(
        prompt: commandPrompt,
        text: widget.terminal.command,
        color: context.colors.ink,
        showsCursor: isRunning && lines.isEmpty,
      ),
      for (int index = 0; index < lines.length; index += 1)
        _TerminalLine(
          prompt: null,
          text: lines[index],
          color: context.colors.ink,
          showsCursor: isRunning && index == lines.length - 1,
        ),
      if (problem != null)
        _TerminalLine(
          prompt: null,
          text: problem,
          color: context.colors.danger,
          showsCursor: false,
        ),
    ];

    return Semantics(
      label: describeTerminalLabel(widget.terminal.subscription),
      liveRegion: true,
      child: ConstrainedBox(
        constraints: const BoxConstraints(
          maxHeight: AppSizes.logMaximumHeight,
        ),
        child: SingleChildScrollView(
          reverse: true,
          child: SelectionArea(child: CodePanel(lines: shownLines)),
        ),
      ),
    );
  }

  Widget _buildKeysRow() {
    final LayoutDensity layoutDensity = LayoutDensity.of(context);
    final double controlHeight = AppSizes.controlHeightFor(layoutDensity);

    return Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: <Widget>[
        Expanded(
          child: TextField(
            controller: _keysController,
            autocorrect: false,
            enableSuggestions: false,
            style: context.textStyles.body.merge(AppTextStyles.monospace),
            onSubmitted: (String _) => unawaited(_sendKeys()),
            decoration: InputDecoration(
              hintText: terminalPlaceholder,
              semanticCounterText: describeTerminalLabel(
                widget.terminal.subscription,
              ),
            ),
          ),
        ),
        const SizedBox(width: AppSpacing.space2),
        SizedBox(
          height: controlHeight,
          child: AppButton.secondary(
            label: sendLabel,
            icon: AppIconKind.send,
            onPressed: () => unawaited(_sendKeys()),
          ),
        ),
      ],
    );
  }

  Future<void> _sendKeys() async {
    final String typed = _keysController.text;
    _keysController.clear();
    final ActionOutcome outcome = await widget.onType('$typed$_enterKey');
    final bool isFieldFree = mounted && _keysController.text.isEmpty;
    if (outcome == ActionOutcome.refused && isFieldFree) {
      _keysController.text = typed;
    }
  }
}

class _TerminalLine extends StatelessWidget {
  const _TerminalLine({
    required this.prompt,
    required this.text,
    required this.color,
    required this.showsCursor,
  });

  final String? prompt;
  final String text;
  final Color color;
  final bool showsCursor;

  @override
  Widget build(BuildContext context) {
    final String? shownPrompt = prompt;

    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space4),
      child: Text.rich(
        TextSpan(
          style: TextStyle(color: color),
          children: <InlineSpan>[
            if (shownPrompt != null)
              TextSpan(
                text: shownPrompt,
                style: TextStyle(color: context.colors.inkMuted),
              ),
            if (shownPrompt != null)
              const WidgetSpan(child: SizedBox(width: AppSpacing.space2)),
            TextSpan(text: text),
            if (showsCursor) const WidgetSpan(child: BlinkingCursor()),
          ],
        ),
      ),
    );
  }
}
