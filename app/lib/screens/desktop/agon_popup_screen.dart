import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_session.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/desktop/desktop_control.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/screens/agon/agon_message_box.dart';
import 'package:agent_orchestration/screens/agon/agon_talk.dart';
import 'package:agent_orchestration/screens/chat/message_box_room.dart';
import 'package:agent_orchestration/screens/chat/message_files.dart';
import 'package:agent_orchestration/screens/desktop/private_button.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';
import 'package:agent_orchestration/widgets/context_chip.dart';

const String openFullAppLabel = 'Open the full app';
const String seesScreenText = 'Agon sees the screen';
const String seesNothingText = 'Agon sees nothing';

class AgonPopupScreen extends StatefulWidget {
  const AgonPopupScreen({
    required this.dependencies,
    required this.control,
    required this.session,
    required this.popupNavigation,
    required this.appNavigation,
    required this.onFullAppChosen,
    required this.onClosed,
    super.key,
  });

  final AppDependencies dependencies;
  final DesktopControl control;
  final AgonSession session;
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
  late final MessageFiles _files = MessageFiles(
    attachFile: widget.dependencies.agonRepository.attachFile,
  );

  @override
  void initState() {
    super.initState();
    unawaited(widget.session.messageSettings.restoreChoice());
  }

  @override
  void dispose() {
    _files.dispose();
    super.dispose();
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
          AppIconButton.quiet(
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
        files: _files,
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
