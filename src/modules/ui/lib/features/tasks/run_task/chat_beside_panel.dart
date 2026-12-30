import 'dart:math';

import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:flutter/widgets.dart';

const double _leastStackedPartHeight = 256;
const double _leastStackedHeight =
    2 * _leastStackedPartHeight + AppSpacing.space4;
const ValueKey<String> _chatKey = ValueKey<String>('chat');
const ValueKey<String> _gapKey = ValueKey<String>('gap');
const ValueKey<String> _panelKey = ValueKey<String>('panel');

enum PanelSide {
  left,
  right;

  PanelSide get opposite {
    return this == PanelSide.left ? PanelSide.right : PanelSide.left;
  }
}

final class SidePanel {
  const SidePanel({required this.side, required this.content});

  final PanelSide side;
  final Widget content;
}

class ChatBesidePanel extends StatelessWidget {
  const ChatBesidePanel({
    required this.chat,
    required this.sidePanel,
    super.key,
  });

  final Widget chat;
  final SidePanel? sidePanel;

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: _buildFitted);
  }

  Widget _buildFitted(BuildContext context, BoxConstraints limits) {
    final bool isSideBySide = LayoutSize.of(context).isLarge;
    final bool isStacked = sidePanel != null && !isSideBySide;
    final double height = isStacked
        ? max(limits.maxHeight, _leastStackedHeight)
        : limits.maxHeight;
    return SingleChildScrollView(
      primary: false,
      child: SizedBox(
        height: height,
        child: Flex(
          direction: isSideBySide ? Axis.horizontal : Axis.vertical,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: isSideBySide && sidePanel?.side == PanelSide.left
              ? _listParts(isSideBySide).reversed.toList()
              : _listParts(isSideBySide),
        ),
      ),
    );
  }

  List<Widget> _listParts(bool isSideBySide) {
    final SidePanel? panel = sidePanel;
    return <Widget>[
      Expanded(key: _chatKey, child: chat),
      if (panel != null)
        SizedBox.square(
          key: _gapKey,
          dimension: isSideBySide ? AppSpacing.space6 : AppSpacing.space4,
        ),
      if (panel != null) Expanded(key: _panelKey, child: panel.content),
    ];
  }
}
