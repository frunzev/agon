import 'dart:math';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:agent_orchestration/theme/page_metrics.dart';
import 'package:agent_orchestration/widgets/gaps.dart';

const double _topAreaHeightShare = 0.4;
const double _stepsPanelWidthShare = 0.4;

class RunChatLayout extends StatelessWidget {
  const RunChatLayout({
    required this.topItems,
    required this.stepsPanel,
    required this.conversation,
    this.requirements,
    super.key,
  });

  final List<Widget> topItems;
  final Widget stepsPanel;
  final Widget conversation;
  final Widget? requirements;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: pagePaddingFor(LayoutSize.of(context)),
      child: LayoutBuilder(builder: _buildFittedPage),
    );
  }

  Widget _buildFittedPage(BuildContext context, BoxConstraints limits) {
    final bool hasStepsBeside = !LayoutSize.of(context).isCompact;
    final double topAreaMaximumHeight = limits.maxHeight * _topAreaHeightShare;
    final Widget topArea = Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: spaceVertically(<Widget>[
        ...topItems,
        if (!hasStepsBeside) stepsPanel,
      ], pageGap),
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        ConstrainedBox(
          constraints: BoxConstraints(maxHeight: topAreaMaximumHeight),
          child: SingleChildScrollView(child: topArea),
        ),
        const SizedBox(height: pageGap),
        Expanded(
          child: _buildBody(
            layoutSize: LayoutSize.of(context),
            pageWidth: limits.maxWidth,
          ),
        ),
      ],
    );
  }

  Widget _buildBody({
    required LayoutSize layoutSize,
    required double pageWidth,
  }) {
    final Widget? shownRequirements = requirements;
    if (shownRequirements != null) {
      return _buildRequirementsBody(
        shownRequirements,
        hasChatBeside: layoutSize.isLarge,
      );
    }

    final bool hasStepsBeside = !layoutSize.isCompact;
    final double stepsPanelWidth = min(
      AppSizes.runStepsPanelWidth,
      pageWidth * _stepsPanelWidthShare,
    );

    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        Expanded(child: conversation),
        if (hasStepsBeside) const SizedBox(width: AppSpacing.space6),
        if (hasStepsBeside)
          SizedBox(
            width: stepsPanelWidth,
            child: SingleChildScrollView(child: stepsPanel),
          ),
      ],
    );
  }

  Widget _buildRequirementsBody(
    Widget shownRequirements, {
    required bool hasChatBeside,
  }) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        if (hasChatBeside) Expanded(child: conversation),
        if (hasChatBeside) const SizedBox(width: AppSpacing.space6),
        Expanded(child: SingleChildScrollView(child: shownRequirements)),
      ],
    );
  }
}
