import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

const Radius _outerCorner = Radius.circular(AppRadii.panel);
const Radius _innerCorner = Radius.circular(AppRadii.panel - AppBorders.thin);
const Radius _innerEdgeCorner = Radius.elliptical(
  AppRadii.panel - AppBorders.route,
  AppRadii.panel - AppBorders.thin,
);
const double _edgeWidthAtCorners = AppRadii.panel / 2;

class AttentionCard extends StatelessWidget {
  const AttentionCard({required this.child, super.key});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    return CustomPaint(
      painter: _AttentionCardPainter(context.colors),
      child: Padding(
        padding: const EdgeInsets.fromLTRB(
          AppBorders.route + AppSpacing.space5,
          AppBorders.thin + AppSpacing.space4,
          AppBorders.thin + AppSpacing.space5,
          AppBorders.thin + AppSpacing.space4,
        ),
        child: child,
      ),
    );
  }
}

class _AttentionCardPainter extends CustomPainter {
  const _AttentionCardPainter(this.colors);

  final AppColors colors;

  @override
  void paint(Canvas canvas, Size size) {
    final RRect outline = RRect.fromRectAndRadius(
      Offset.zero & size,
      _outerCorner,
    );
    final RRect inside = RRect.fromLTRBAndCorners(
      AppBorders.route,
      AppBorders.thin,
      size.width - AppBorders.thin,
      size.height - AppBorders.thin,
      topLeft: _innerEdgeCorner,
      topRight: _innerCorner,
      bottomRight: _innerCorner,
      bottomLeft: _innerEdgeCorner,
    );
    final Rect edgeArea = Rect.fromLTWH(
      0,
      0,
      _edgeWidthAtCorners,
      size.height,
    );

    canvas.drawRRect(outline, Paint()..color = colors.raised);
    canvas.drawDRRect(outline, inside, Paint()..color = colors.line);
    canvas.clipRect(edgeArea);
    canvas.drawDRRect(outline, inside, Paint()..color = colors.attention);
  }

  @override
  bool shouldRepaint(_AttentionCardPainter oldPainter) {
    return oldPainter.colors != colors;
  }
}
