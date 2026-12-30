import 'dart:async';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_page_layout.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_place_select.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_places.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_session.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_talk.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_writing_bar.dart';
import 'package:agent_orchestration/features/main_window/api.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/chat/message_box_room.dart';
import 'package:agent_orchestration/shared/chat/message_files.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_parts.dart';
import 'package:flutter/widgets.dart';

const double _popupUnderPageHeightShare = 0.6;
const double _popupOverPageHeightShare = 0.7;

class AgonHost extends StatefulWidget {
  const AgonHost({
    required this.dependencies,
    required this.navigation,
    required this.session,
    required this.child,
    super.key,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final AgonSession session;
  final Widget child;

  @override
  State<AgonHost> createState() => _AgonHostState();
}

class _AgonHostState extends State<AgonHost> {
  final GlobalKey _messageBoxKey = GlobalKey();
  late final AgonTalk _talk = AgonTalk(
    dependencies: widget.dependencies,
    navigation: widget.navigation,
    session: widget.session,
  );
  late final MessageFiles _files = MessageFiles(
    attachFile: widget.dependencies.agonRepository.attachFile,
  );
  AgonPlacement _chosenPlacement = AgonPlacement.popup;

  @override
  void initState() {
    super.initState();
    unawaited(widget.session.messageSettings.restoreChoice());
    unawaited(_restorePlacement());
  }

  @override
  void dispose() {
    _files.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: widget.dependencies.agonStage,
      builder: _buildFitting,
    );
  }

  Widget _buildFitting(BuildContext context, Widget? _) {
    return LayoutBuilder(builder: _buildLayout);
  }

  Widget _buildLayout(BuildContext context, BoxConstraints limits) {
    final LayoutSize layoutSize = LayoutSize.of(context);
    final AgonPlacement placement = fitPlacement(_chosenPlacement, layoutSize);
    final bool isOpen = widget.navigation.isAgonOpen;
    final bool isPopup = isOpen && placement == AgonPlacement.popup;
    final bool isPanel = isOpen && placement == AgonPlacement.panel;
    final bool isUnderPage = layoutSize.isCompact || _isAgonWriting();

    final Widget page = AgonPageLayout(
      page: widget.child,
      writingBar: AgonWritingBar(stage: widget.dependencies.agonStage),
      chat: switch (isOpen) {
        false => _buildDock(placement, layoutSize),
        true when isPopup && isUnderPage => AgonPopup(
          maximumHeight: limits.maxHeight * _popupUnderPageHeightShare,
          child: _buildPopupFrame(layoutSize),
        ),
        true => null,
      },
    );
    if (layoutSize.isCompact) {
      return page;
    }

    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(
          child: StageFrame(
            child: Stack(
              alignment: Alignment.bottomCenter,
              children: <Widget>[
                Positioned.fill(child: page),
                if (isPopup && !isUnderPage)
                  AgonPopup(
                    maximumHeight:
                        limits.maxHeight * _popupOverPageHeightShare,
                    child: _buildPopupFrame(layoutSize),
                  ),
              ],
            ),
          ),
        ),
        if (isPanel)
          AgonPanel(
            child: AgonFrame.filling(
              dependencies: widget.dependencies,
              headerTools: _buildPlaceSelect(placement, SelectParts.whole),
              messageBox: _buildMessageBox(
                room: MessageBoxRoom.narrow,
                placeSelect: null,
              ),
              onItemOpened: _openItem,
              onIdeaChosen: _sendIdea,
              onClosed: widget.navigation.closeAgon,
            ),
          ),
      ],
    );
  }

  bool _isAgonWriting() {
    final AgonStage stage = widget.dependencies.agonStage;
    return widget.navigation.currentRoute is AgonWorkRoute ||
        stage.taskMessage != null;
  }

  Widget _buildDock(AgonPlacement placement, LayoutSize layoutSize) {
    final bool pageHasOwnBox = widget.navigation.currentRoute is TaskRunRoute;
    final MessageBoxRoom room = _chooseRoom(layoutSize);

    return ExcludeFocus(
      excluding: pageHasOwnBox,
      child: Offstage(
        offstage: pageHasOwnBox,
        child: AgonDock(
          child: _buildMessageBox(
            room: room,
            placeSelect: _buildPlaceSelect(placement, room.valueParts),
          ),
        ),
      ),
    );
  }

  Widget _buildPopupFrame(LayoutSize layoutSize) {
    return AgonFrame.fitted(
      dependencies: widget.dependencies,
      headerTools: _buildPlaceSelect(AgonPlacement.popup, SelectParts.whole),
      messageBox: _buildMessageBox(
        room: _chooseRoom(layoutSize),
        placeSelect: null,
      ),
      onItemOpened: _openItem,
      onIdeaChosen: _sendIdea,
      onClosed: widget.navigation.closeAgon,
    );
  }

  MessageBoxRoom _chooseRoom(LayoutSize layoutSize) {
    return layoutSize.isCompact ? MessageBoxRoom.phone : MessageBoxRoom.wide;
  }

  Widget _buildPlaceSelect(AgonPlacement placement, SelectParts parts) {
    return AgonPlaceSelect(
      placement: placement,
      parts: parts,
      onChosen: (AgonPlacement chosen) => unawaited(_choosePlacement(chosen)),
    );
  }

  Widget _buildMessageBox({
    required MessageBoxRoom room,
    required Widget? placeSelect,
  }) {
    return AgonMessageBox(
      key: _messageBoxKey,
      dependencies: widget.dependencies,
      navigation: widget.navigation,
      settings: widget.session.messageSettings,
      files: _files,
      room: room,
      contextChip: null,
      placeSelect: placeSelect,
      onSend: _talk.send,
      onStop: () => unawaited(_talk.stop(context)),
    );
  }

  Future<void> _restorePlacement() async {
    final AgonPlacement? stored = await widget.dependencies.agonPlacementStore
        .readPlacement();
    if (stored == null || !mounted) {
      return;
    }

    setState(() => _chosenPlacement = stored);
    final bool showsPanel =
        stored == AgonPlacement.panel && LayoutSize.of(context).isLarge;
    if (showsPanel) {
      widget.navigation.openAgon();
    }
  }

  Future<void> _choosePlacement(AgonPlacement placement) async {
    setState(() => _chosenPlacement = placement);
    widget.navigation.openAgon();
    await widget.dependencies.agonPlacementStore.savePlacement(placement);
  }

  void _openItem(AgonItem chosenItem) {
    unawaited(_talk.openItem(context, chosenItem));
  }

  void _sendIdea(String idea) {
    unawaited(_talk.sendIdea(context, idea));
  }
}
