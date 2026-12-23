import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';

const double _portInset =
    (CanvasMetrics.nodeWidth - CanvasMetrics.portExtent) / 2;

final TextStyle _agentDetailStyle = AppTextStyles.caption
    .merge(AppTextStyles.monospace)
    .copyWith(color: AppColors.inkMuted);
final TextStyle _personDetailStyle = AppTextStyles.caption.copyWith(
  color: AppColors.inkMuted,
);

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
    final TextStyle detailStyle = stepKind == StepKind.person
        ? _personDetailStyle
        : _agentDetailStyle;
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
            style: AppTextStyles.bodyBold,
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
            Positioned.fill(child: _buildOutline(content)),
            _buildPort(top: -CanvasMetrics.portRadius),
            _buildPort(
              top: CanvasMetrics.nodeHeight - CanvasMetrics.portRadius,
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildOutline(Widget content) {
    switch (stepKind) {
      case StepKind.agent:
        return _buildFilledOutline(
          content,
          fill: AppColors.raised,
          edge: AppColors.lineStrong,
        );
      case StepKind.person:
        return _buildFilledOutline(
          content,
          fill: AppColors.attentionTint,
          edge: AppColors.attention,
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

  Widget _buildPort({required double top}) {
    return Positioned(
      top: top,
      left: _portInset,
      child: Container(
        width: CanvasMetrics.portExtent,
        height: CanvasMetrics.portExtent,
        decoration: BoxDecoration(
          color: AppColors.raised,
          shape: BoxShape.circle,
          border: Border.all(
            color: AppColors.lineStrong,
            width: AppBorders.selected,
          ),
        ),
      ),
    );
  }
}
