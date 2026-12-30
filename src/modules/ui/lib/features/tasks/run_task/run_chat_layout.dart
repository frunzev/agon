import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/chat_beside_panel.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/theme/page_metrics.dart';
import 'package:flutter/widgets.dart';

const double _topAreaHeightShare = 0.5;
const double _decisionHeightShare = 0.85;
const double _topItemGap = AppSpacing.space4;
const double _decisionGap = AppSpacing.space3;

class RunChatLayout extends StatelessWidget {
  const RunChatLayout({
    required this.topItems,
    required this.conversation,
    required this.decisions,
    required this.messageBox,
    super.key,
    this.sidePanel,
  });

  final List<Widget> topItems;
  final Widget conversation;
  final List<Widget> decisions;
  final Widget messageBox;
  final SidePanel? sidePanel;

  @override
  Widget build(BuildContext context) {
    final LayoutSize layoutSize = LayoutSize.of(context);
    final bool usesWholeWidth = sidePanel != null && layoutSize.isLarge;
    return Padding(
      padding: pagePaddingFor(layoutSize).copyWith(bottom: AppSpacing.space3),
      child: Align(
        alignment: Alignment.topCenter,
        child: ConstrainedBox(
          constraints: BoxConstraints(
            maxWidth: usesWholeWidth ? double.infinity : AppSizes.chatWidth,
          ),
          child: LayoutBuilder(builder: _buildFittedPage),
        ),
      ),
    );
  }

  Widget _buildFittedPage(BuildContext context, BoxConstraints limits) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _buildShrinkingArea(
          maximumHeight: limits.maxHeight * _topAreaHeightShare,
          gap: _topItemGap,
          children: topItems,
        ),
        const SizedBox(height: AppSpacing.space4),
        Expanded(
          child: ChatBesidePanel(
            chat: LayoutBuilder(builder: _buildChatWithMessageBox),
            sidePanel: sidePanel,
          ),
        ),
      ],
    );
  }

  Widget _buildChatWithMessageBox(BuildContext _, BoxConstraints limits) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(child: LayoutBuilder(builder: _buildChat)),
        const SizedBox(height: _decisionGap),
        _buildShrinkingArea(
          maximumHeight: max(0, limits.maxHeight - 2 * _decisionGap),
          gap: 0,
          children: <Widget>[messageBox],
        ),
      ],
    );
  }

  Widget _buildChat(BuildContext context, BoxConstraints limits) {
    final double heightToShare = max(0, limits.maxHeight - _decisionGap);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(child: conversation),
        if (decisions.isNotEmpty) const SizedBox(height: _decisionGap),
        if (decisions.isNotEmpty)
          _buildShrinkingArea(
            maximumHeight: heightToShare * _decisionHeightShare,
            gap: _decisionGap,
            children: decisions,
          ),
      ],
    );
  }

  Widget _buildShrinkingArea({
    required double maximumHeight,
    required double gap,
    required List<Widget> children,
  }) {
    return ConstrainedBox(
      constraints: BoxConstraints(maxHeight: maximumHeight),
      child: SingleChildScrollView(
        primary: false,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: gap,
          children: children,
        ),
      ),
    );
  }
}
