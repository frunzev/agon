import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_lookup.dart';
import 'package:agent_orchestration/agon/agon_message_settings.dart';
import 'package:agent_orchestration/agon/agon_session.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/product_name.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/screens/agon/agon_message_box.dart';
import 'package:agent_orchestration/screens/agon/agon_page_layout.dart';
import 'package:agent_orchestration/screens/agon/agon_place_select.dart';
import 'package:agent_orchestration/screens/agon/agon_places.dart';
import 'package:agent_orchestration/screens/agon/agon_writing_bar.dart';
import 'package:agent_orchestration/screens/chat/message_box_room.dart';
import 'package:agent_orchestration/screens/chat/message_files.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/shared/submit_refusal.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/stage_frame.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:agent_orchestration/widgets/forms/composer_button.dart';

const double _chatHeightShare = 0.4;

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
  late final AgonMessageSettings _settings = AgonMessageSettings(
    dependencies: widget.dependencies,
  );
  late final MessageFiles _files = MessageFiles(
    attachFile: widget.dependencies.chatRepository.attachFile,
  );
  AgonPlacement _chosenPlacement = AgonPlacement.bottom;

  @override
  void initState() {
    super.initState();
    unawaited(_settings.restoreChoice());
    unawaited(_restorePlacement());
  }

  @override
  void dispose() {
    _settings.dispose();
    _files.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildLayout);
  }

  Widget _buildLayout(BuildContext context, BoxConstraints limits) {
    final LayoutSize layoutSize = LayoutSize.of(context);
    final AgonPlacement placement = _choosePlacementOnPage(layoutSize);
    final bool isOpen = widget.navigation.isAgonOpen;
    final bool isPopup = isOpen && placement == AgonPlacement.popup;
    final bool isPanel = isOpen && placement == AgonPlacement.panel;
    final double chatMaximumHeight = limits.maxHeight * _chatHeightShare;

    final Widget page = AgonPageLayout(
      page: widget.child,
      writingBar: AgonWritingBar(stage: widget.dependencies.agonStage),
      chat: switch ((isPopup, isPanel)) {
        (false, false) => _buildDock(placement, layoutSize, chatMaximumHeight),
        (true, _) when layoutSize.isCompact => AgonPopup(
          child: _buildFittedFrame(placement, layoutSize, chatMaximumHeight),
        ),
        _ => null,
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
                if (isPopup)
                  AgonPopup(
                    child: _buildFittedFrame(
                      placement,
                      layoutSize,
                      chatMaximumHeight,
                    ),
                  ),
              ],
            ),
          ),
        ),
        if (isPanel)
          AgonPanel(
            child: AgonFrame.filling(
              dependencies: widget.dependencies,
              placeSelect: _buildPlaceSelect(placement),
              messageBox: _buildMessageBox(
                room: MessageBoxRoom.narrow,
                placeSelect: null,
              ),
              onItemOpened: _startOpeningItem,
              onIdeaChosen: _sendIdea,
              onClosed: widget.navigation.closeAgon,
            ),
          ),
      ],
    );
  }

  AgonPlacement _choosePlacementOnPage(LayoutSize layoutSize) {
    final AgonPlacement fitting = fitPlacement(_chosenPlacement, layoutSize);
    final AppNavigation navigation = widget.navigation;
    final bool isAskedFromTask =
        navigation.currentRoute is TaskRunRoute && navigation.isAgonAskedHere;
    if (isAskedFromTask && fitting == AgonPlacement.bottom) {
      return AgonPlacement.popup;
    }
    return fitting;
  }

  Widget _buildDock(
    AgonPlacement placement,
    LayoutSize layoutSize,
    double chatMaximumHeight,
  ) {
    final bool pageHasOwnBox = widget.navigation.currentRoute is TaskRunRoute;
    final Widget content = widget.navigation.isAgonOpen
        ? _buildFittedFrame(placement, layoutSize, chatMaximumHeight)
        : _buildMessageBox(
            room: _chooseRoom(layoutSize),
            placeSelect: _buildPlaceSelect(placement),
          );

    return ExcludeFocus(
      excluding: pageHasOwnBox,
      child: Offstage(
        offstage: pageHasOwnBox,
        child: AgonDock(child: content),
      ),
    );
  }

  Widget _buildFittedFrame(
    AgonPlacement placement,
    LayoutSize layoutSize,
    double chatMaximumHeight,
  ) {
    return AgonFrame.fitted(
      dependencies: widget.dependencies,
      placeSelect: _buildPlaceSelect(placement),
      messageBox: _buildMessageBox(
        room: _chooseRoom(layoutSize),
        placeSelect: null,
      ),
      onItemOpened: _startOpeningItem,
      onIdeaChosen: _sendIdea,
      onClosed: widget.navigation.closeAgon,
      chatMaximumHeight: chatMaximumHeight,
    );
  }

  MessageBoxRoom _chooseRoom(LayoutSize layoutSize) {
    return layoutSize.isCompact ? MessageBoxRoom.phone : MessageBoxRoom.wide;
  }

  Widget _buildPlaceSelect(AgonPlacement placement) {
    return AgonPlaceSelect(
      placement: placement,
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
      settings: _settings,
      files: _files,
      room: room,
      placeSelect: placeSelect,
      onSend: _send,
      onStop: () => unawaited(_stop()),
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

  void _startOpeningItem(AgonItem item) {
    unawaited(_openItem(item));
  }

  Future<void> _openItem(AgonItem item) {
    return runShowingRefusal(
      context: context,
      title: item.title,
      actionLabel: 'Open',
      action: () async => openAgonItem(
        item: findAgonItem(
          kind: item.kind,
          id: item.id,
          dependencies: widget.dependencies,
        ),
        dependencies: widget.dependencies,
        navigation: widget.navigation,
      ),
    );
  }

  void _sendIdea(String idea) {
    unawaited(
      runShowingRefusal(
        context: context,
        title: productName,
        actionLabel: sendMessageLabel,
        action: () => _sendToAgon(idea),
      ),
    );
  }

  Future<SubmitRefusal?> _send(String text) {
    return catchRefusal(
      actionLabel: sendMessageLabel,
      action: () => _sendToAgon(text),
    );
  }

  Future<void> _sendToAgon(String text) {
    widget.navigation.openAgon();
    return widget.session.sendUserMessage(
      text,
      choice: _settings.choice,
      runnerOfNewChat: _settings.runsOn,
    );
  }

  Future<void> _stop() {
    return runShowingRefusal(
      context: context,
      title: productName,
      actionLabel: stopAgentLabel,
      action: widget.dependencies.agonRepository.stop,
    );
  }
}
