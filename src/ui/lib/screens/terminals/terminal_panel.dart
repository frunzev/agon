import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/runner_terminal.dart';
import 'package:agent_orchestration/data/repository/terminal_repository.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/terminals/terminal_body.dart';
import 'package:agent_orchestration/screens/terminals/terminal_session.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';
import 'package:agent_orchestration/widgets/headed_panel.dart';

const String closeTerminalLabel = 'Close terminal';

class TerminalPanel extends StatefulWidget {
  const TerminalPanel({
    required this.repository,
    required this.place,
    required this.runnerName,
    required this.onClosed,
    super.key,
    this.moveButton,
  });

  final TerminalRepository repository;
  final TerminalPlace place;
  final String runnerName;
  final VoidCallback onClosed;
  final Widget? moveButton;

  @override
  State<TerminalPanel> createState() => _TerminalPanelState();
}

class _TerminalPanelState extends State<TerminalPanel> {
  late final TerminalSession _session = TerminalSession(
    repository: widget.repository,
    place: widget.place,
  );

  @override
  void dispose() {
    _session.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return HeadedPanel(
      icon: AppIconKind.terminal,
      title: Text(
        widget.runnerName,
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
        style: context.textStyles.small.copyWith(
          fontWeight: AppFontWeights.bold,
        ),
      ),
      actions: <Widget>[
        ?widget.moveButton,
        AppIconButton.panelHead(
          label: closeTerminalLabel,
          icon: AppIconKind.close,
          onPressed: widget.onClosed,
        ),
      ],
      body: Expanded(child: TerminalBody(session: _session)),
    );
  }
}
