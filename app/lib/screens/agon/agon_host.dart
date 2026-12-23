import 'dart:async';

import 'package:flutter/material.dart';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_item_lookup.dart';
import 'package:agent_orchestration/agon/agon_session.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/product_name.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/screens/agon/agon_writing_bar.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_size.dart';

const double _panelWidth = 360;
const double _popupWidth = 380;
const double _popupHeight = 520;
const double _compactHeightShare = 0.5;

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
  AgonPlacement _placement = AgonPlacement.popup;

  @override
  void initState() {
    super.initState();
    unawaited(_readPlacement());
  }

  @override
  Widget build(BuildContext context) {
    final Widget page = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(child: widget.child),
        AgonWritingBar(stage: widget.dependencies.agonStage),
      ],
    );
    final bool isOpen = widget.navigation.isAgonOpen;

    if (LayoutSize.of(context).isCompact) {
      return Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: <Widget>[
          Expanded(child: page),
          if (isOpen)
            SizedBox(
              height: MediaQuery.sizeOf(context).height * _compactHeightShare,
              child: _buildFrame(null),
            ),
        ],
      );
    }

    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(
          child: Stack(
            children: <Widget>[
              Positioned.fill(child: page),
              if (isOpen && _placement.showsPopup) _buildPopup(),
            ],
          ),
        ),
        if (isOpen && _placement.showsPanel)
          Container(
            width: _panelWidth,
            decoration: const BoxDecoration(
              border: Border(left: BorderSide(color: AppColors.line)),
            ),
            child: _buildFrame(_placement),
          ),
      ],
    );
  }

  Widget _buildPopup() {
    return Positioned(
      right: AppSpacing.space4,
      bottom: AppSpacing.space4,
      width: _popupWidth,
      top: AppSpacing.space4,
      child: Align(
        alignment: Alignment.bottomRight,
        child: Container(
          constraints: const BoxConstraints(maxHeight: _popupHeight),
          clipBehavior: Clip.antiAlias,
          foregroundDecoration: BoxDecoration(
            border: Border.all(color: AppColors.lineStrong),
            borderRadius: BorderRadius.circular(AppRadii.panel),
          ),
          decoration: BoxDecoration(
            borderRadius: BorderRadius.circular(AppRadii.panel),
          ),
          child: _buildFrame(_placement),
        ),
      ),
    );
  }

  Widget _buildFrame(AgonPlacement? placement) {
    return AgonFrame(
      agonRepository: widget.dependencies.agonRepository,
      placement: placement,
      onPlacementChosen: (AgonPlacement chosen) =>
          unawaited(_choosePlacement(chosen)),
      onItemOpened: (AgonItem item) => unawaited(_openItem(item)),
      onSend: _send,
      onClosed: widget.navigation.closeAgon,
    );
  }

  Future<void> _readPlacement() async {
    final AgonPlacement? chosen = await widget.dependencies.agonPlacementStore
        .readPlacement();
    if (chosen != null && mounted) {
      setState(() => _placement = chosen);
    }
  }

  Future<void> _choosePlacement(AgonPlacement placement) async {
    setState(() => _placement = placement);
    await widget.dependencies.agonPlacementStore.savePlacement(placement);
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

  Future<ActionOutcome> _send(String text) {
    return runShowingRefusal(
      context: context,
      title: productName,
      actionLabel: 'Send',
      action: () => widget.session.sendUserMessage(text),
    );
  }
}
