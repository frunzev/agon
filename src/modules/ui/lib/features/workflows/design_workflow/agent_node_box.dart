import 'package:agent_orchestration/features/workflows/design_workflow/canvas_geometry.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/dashed_outline_painter.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/step_kind.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_density.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/blinking_cursor.dart';
import 'package:agent_orchestration/shared/widgets/clickable.dart';
import 'package:agent_orchestration/shared/widgets/kept_in_view.dart';
import 'package:flutter/material.dart';

const int _lineCount = 1;

class AgentNodeBox extends StatelessWidget {
  const AgentNodeBox({required this.node, required this.onPressed, super.key});

  final DiagramNode node;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    final VoidCallback? press = onPressed;
    final Widget box = SizedBox(
      width: CanvasMetrics.nodeWidth,
      height: CanvasMetrics.nodeHeightFor(LayoutDensity.of(context)),
      child: CustomPaint(
        foregroundPainter: node.isBeingAdded
            ? DashedOutlinePainter(color: context.colors.action)
            : null,
        child: DecoratedBox(
          decoration: _buildOutline(context.colors),
          child: _buildContent(context),
        ),
      ),
    );

    final Widget shownBox = node.isBeingAdded ? KeptInView(child: box) : box;

    return Semantics(
      label: '${node.name}, ${node.kindText}',
      button: press != null,
      selected: node.isSelected,
      onTap: press,
      excludeSemantics: true,
      child: press == null
          ? shownBox
          : Clickable(onTap: press, child: shownBox),
    );
  }

  Widget _buildContent(BuildContext context) {
    final String? target = node.targetText;

    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space4),
      child: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpacing.space1,
        children: <Widget>[
          _buildName(context),
          _buildDetail(context, node.kindText),
          if (target != null) _buildDetail(context, target),
        ],
      ),
    );
  }

  Widget _buildName(BuildContext context) {
    final AgentKind? agent = node.agent;

    return Row(
      spacing: AppSpacing.space2,
      children: <Widget>[
        if (agent != null) buildAgentMonogram(agent),
        if (node.stepKind == StepKind.person)
          const AppIcon(AppIconKind.person),
        Flexible(
          child: Row(
            children: <Widget>[
              Flexible(
                child: Text(
                  node.name,
                  style: context.textStyles.bodyBold,
                  maxLines: _lineCount,
                  overflow: TextOverflow.ellipsis,
                ),
              ),
              if (node.isBeingAdded) const BlinkingCursor(),
            ],
          ),
        ),
      ],
    );
  }

  Widget _buildDetail(BuildContext context, String detail) {
    return Text(
      detail,
      style: context.textStyles.smallMuted,
      maxLines: _lineCount,
      overflow: TextOverflow.ellipsis,
    );
  }

  BoxDecoration _buildOutline(AppColors colors) {
    final BorderRadius corners = BorderRadius.circular(AppRadii.panel);
    if (node.isBeingAdded) {
      return BoxDecoration(color: colors.actionTint, borderRadius: corners);
    }

    final bool isPerson = node.stepKind == StepKind.person;
    final Color edge = isPerson ? colors.attention : colors.lineStrong;

    return BoxDecoration(
      color: isPerson ? colors.attentionTint : colors.raised,
      border: node.isSelected
          ? Border.all(color: colors.action, width: AppBorders.selected)
          : Border.all(color: edge),
      borderRadius: corners,
    );
  }
}
