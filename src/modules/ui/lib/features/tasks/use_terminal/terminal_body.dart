import 'dart:async';

import 'package:agent_orchestration/features/tasks/use_terminal/terminal_input.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_session.dart';
import 'package:agent_orchestration/features/tasks/use_terminal/terminal_text.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';

const String openingTerminalText = 'Opening the terminal…';
const String endedTerminalText = 'The terminal ended.';

class TerminalBody extends StatefulWidget {
  const TerminalBody({required this.session, super.key});

  final TerminalSession session;

  @override
  State<TerminalBody> createState() => _TerminalBodyState();
}

class _TerminalBodyState extends State<TerminalBody> {
  final GlobalKey<TerminalInputState> _input = GlobalKey<TerminalInputState>();
  Offset _pressedAt = Offset.zero;

  @override
  Widget build(BuildContext context) {
    return Listener(
      behavior: HitTestBehavior.opaque,
      onPointerDown: (PointerDownEvent press) => _pressedAt = press.position,
      onPointerUp: _startTypingAfterTap,
      child: Container(
        color: context.colors.sunken,
        padding: const EdgeInsets.all(AppSpacing.space4),
        child: Stack(
          children: <Widget>[
            Positioned.fill(child: LayoutBuilder(builder: _buildFitted)),
            Positioned(
              left: 0,
              bottom: 0,
              child: TerminalInput(key: _input, onTyped: widget.session.type),
            ),
          ],
        ),
      ),
    );
  }

  void _startTypingAfterTap(PointerUpEvent release) {
    final double movedDistance = (release.position - _pressedAt).distance;
    if (movedDistance < kTouchSlop) {
      scheduleMicrotask(_startTyping);
    }
  }

  void _startTyping() {
    _input.currentState?.startTyping();
  }

  Widget _buildFitted(BuildContext context, BoxConstraints limits) {
    widget.session.fitTo(
      fitTerminalSize(
        area: limits.biggest,
        style: context.textStyles.code,
        textScaler: MediaQuery.textScalerOf(context),
      ),
    );
    return SingleChildScrollView(
      reverse: true,
      primary: false,
      child: ConstrainedBox(
        constraints: BoxConstraints(minHeight: limits.maxHeight),
        child: ListenableBuilder(
          listenable: widget.session,
          builder: _buildContent,
        ),
      ),
    );
  }

  Widget _buildContent(BuildContext context, Widget? _) {
    final RunnerTerminal? terminal = widget.session.terminal;
    final SubmitRefusal? refusal = widget.session.refusal;
    final TextStyle mutedCode = context.textStyles.code.copyWith(
      color: context.colors.inkMuted,
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        if (terminal != null) _buildScreen(context, terminal),
        if (terminal == null && refusal == null)
          Text(openingTerminalText, style: mutedCode),
        if (terminal != null && !terminal.isOpen)
          Text(terminal.problem ?? endedTerminalText, style: mutedCode),
        if (refusal != null) SubmitRefusalBanner(refusal: refusal),
      ],
    );
  }

  Widget _buildScreen(BuildContext context, RunnerTerminal terminal) {
    return SelectionArea(
      child: DefaultTextStyle(
        style: context.textStyles.code,
        child: Text.rich(
          buildTerminalText(
            terminal: terminal,
            cursorStyle: TextStyle(
              color: context.colors.sunken,
              backgroundColor: context.colors.ink,
            ),
          ),
        ),
      ),
    );
  }
}
