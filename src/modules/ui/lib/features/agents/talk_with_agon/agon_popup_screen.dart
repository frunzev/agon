import 'dart:async';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_session.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_talk.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/private_button.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/chat/message_box_room.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/context_chip.dart';
import 'package:flutter/widgets.dart';

const String openFullAppLabel = 'Open the full app';
const String seesScreenText = 'Agon sees the screen';
const String seesNothingText = 'Agon sees nothing';

class AgonPopupScreen extends StatefulWidget {
  const AgonPopupScreen({
    required this.dependencies,
    required this.control,
    required this.session,
    required this.files,
    required this.popupNavigation,
    required this.appNavigation,
    required this.onFullAppChosen,
    required this.onClosed,
    super.key,
  });

  final AppDependencies dependencies;
  final DesktopControl control;
  final AgonSession session;
  final MessageFiles files;
  final AppNavigation popupNavigation;
  final AppNavigation appNavigation;
  final VoidCallback onFullAppChosen;
  final VoidCallback onClosed;

  @override
  State<AgonPopupScreen> createState() => _AgonPopupScreenState();
}

class _AgonPopupScreenState extends State<AgonPopupScreen> {
  late final AgonTalk _talk = AgonTalk(
    dependencies: widget.dependencies,
    navigation: widget.appNavigation,
    session: widget.session,
  );

  @override
  void initState() {
    super.initState();
    unawaited(widget.session.messageSettings.restoreChoice());
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(listenable: widget.control, builder: _buildFrame);
  }

  Widget _buildFrame(BuildContext context, Widget? _) {
    return AgonFrame.filling(
      dependencies: widget.dependencies,
      headerTools: Row(
        mainAxisSize: MainAxisSize.min,
        spacing: AppSpacing.space1,
        children: <Widget>[
          PrivateButton(control: widget.control),
          AppIconButton.roundQuiet(
            label: openFullAppLabel,
            icon: AppIconKind.newWindow,
            onPressed: _openFullApp,
          ),
        ],
      ),
      messageBox: AgonMessageBox(
        dependencies: widget.dependencies,
        navigation: widget.popupNavigation,
        settings: widget.session.messageSettings,
        files: widget.files,
        room: MessageBoxRoom.narrow,
        contextChip: widget.control.isPrivate
            ? const ContextChip(icon: AppIconKind.lock, label: seesNothingText)
            : const ContextChip(icon: AppIconKind.eye, label: seesScreenText),
        placeSelect: null,
        onSend: _talk.send,
        onStop: () => unawaited(_talk.stop(context)),
      ),
      onItemOpened: (AgonItem openedItem) =>
          unawaited(_openInFullApp(openedItem)),
      onIdeaChosen: (String idea) => unawaited(_talk.sendIdea(context, idea)),
      onClosed: widget.onClosed,
    );
  }

  void _openFullApp() {
    widget.appNavigation.openAgon();
    widget.onFullAppChosen();
  }

  Future<void> _openInFullApp(AgonItem openedItem) async {
    final ActionOutcome outcome = await _talk.openItem(context, openedItem);
    if (outcome == ActionOutcome.done) {
      widget.onFullAppChosen();
    }
  }
}
