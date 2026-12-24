import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/theme/theme_context.dart';

const double _portInset =
    (CanvasMetrics.nodeWidth - CanvasMetrics.portExtent) / 2;

class AgentNodeBox extends StatelessWidget {
  const AgentNodeBox({
    required this.kindText,
    required this.name,
    required this.targetText,
    required this.stepKind,
    super.key,
  });

  final String kindText;
  final String name;
  final String? targetText;
  final StepKind stepKind;

  @override
  Widget build(BuildContext context) {
    final String? target = targetText;
    final TextStyle personDetailStyle = context.textStyles.caption.copyWith(
      color: context.colors.inkMuted,
    );
    final TextStyle detailStyle = stepKind == StepKind.person
        ? personDetailStyle
        : personDetailStyle.merge(AppTextStyles.monospace);
    final Widget content = Padding(
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpacing.space3,
        vertical: AppSpacing.space2,
      ),
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          Text(kindText, style: detailStyle, maxLines: 1),
          Text(
            name,
            style: context.textStyles.bodyBold,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
          if (target != null)
            Text(
              target,
              style: detailStyle,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
        ],
      ),
    );

    return Semantics(
      label: '$name, $kindText',
      excludeSemantics: true,
      child: SizedBox(
        width: CanvasMetrics.nodeWidth,
        height: CanvasMetrics.nodeHeight,
        child: Stack(
          clipBehavior: Clip.none,
          children: <Widget>[
            Positioned.fill(child: _buildOutline(context, content)),
            _buildPort(context, top: -CanvasMetrics.portRadius),
            _buildPort(
              context,
              top: CanvasMetrics.nodeHeight - CanvasMetrics.portRadius,
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildOutline(BuildContext context, Widget content) {
    switch (stepKind) {
      case StepKind.agent:
        return _buildFilledOutline(
          content,
          fill: context.colors.raised,
          edge: context.colors.lineStrong,
        );
      case StepKind.person:
        return _buildFilledOutline(
          content,
          fill: context.colors.attentionTint,
          edge: context.colors.attention,
        );
    }
  }

  Widget _buildFilledOutline(
    Widget content, {
    required Color fill,
    required Color edge,
  }) {
    return DecoratedBox(
      decoration: BoxDecoration(
        color: fill,
        border: Border.all(color: edge),
        borderRadius: BorderRadius.circular(AppRadii.panel),
      ),
      child: content,
    );
  }

  Widget _buildPort(BuildContext context, {required double top}) {
    return Positioned(
      top: top,
      left: _portInset,
      child: Container(
        width: CanvasMetrics.portExtent,
        height: CanvasMetrics.portExtent,
        decoration: BoxDecoration(
          color: context.colors.raised,
          shape: BoxShape.circle,
          border: Border.all(
            color: context.colors.lineStrong,
            width: AppBorders.selected,
          ),
        ),
      ),
    );
  }
}
