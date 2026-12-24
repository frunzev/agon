import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/empty_state_frame.dart';

const double _checkerSquare = AppSpacing.space4 / 2;

class FileFrame extends StatelessWidget {
  const FileFrame({required this.child, super.key});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.all(AppSpacing.space5),
      decoration: BoxDecoration(
        border: Border.all(color: context.colors.line),
        borderRadius: BorderRadius.circular(AppRadii.panel),
      ),
      child: child,
    );
  }
}

class ImageFrame extends StatelessWidget {
  const ImageFrame({required this.child, super.key});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    return ClipRRect(
      borderRadius: BorderRadius.circular(AppRadii.panel),
      child: CustomPaint(
        painter: _CheckerboardPainter(
          paperColor: context.colors.paper,
          squareColor: context.colors.raised,
        ),
        child: Container(
          padding: const EdgeInsets.all(AppSpacing.space5),
          decoration: BoxDecoration(
            border: Border.all(color: context.colors.line),
            borderRadius: BorderRadius.circular(AppRadii.panel),
          ),
          alignment: Alignment.center,
          child: child,
        ),
      ),
    );
  }
}

class EmptySection extends StatelessWidget {
  const EmptySection({required this.title, required this.children, super.key});

  final String title;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    return EmptyStateFrame(
      title: title,
      titleStyle: context.textStyles.heading,
      children: children,
    );
  }
}

class _CheckerboardPainter extends CustomPainter {
  const _CheckerboardPainter({
    required this.paperColor,
    required this.squareColor,
  });

  final Color paperColor;
  final Color squareColor;

  @override
  void paint(Canvas canvas, Size size) {
    final Paint paperPaint = Paint()..color = paperColor;
    final Paint raisedPaint = Paint()..color = squareColor;
    canvas.drawRect(Offset.zero & size, paperPaint);

    final int columns = (size.width / _checkerSquare).ceil();
    final int rows = (size.height / _checkerSquare).ceil();
    for (int row = 0; row < rows; row += 1) {
      for (int column = (row + 1) % 2; column < columns; column += 2) {
        final Rect square = Rect.fromLTWH(
          column * _checkerSquare,
          row * _checkerSquare,
          _checkerSquare,
          _checkerSquare,
        );
        canvas.drawRect(square, raisedPaint);
      }
    }
  }

  @override
  bool shouldRepaint(_CheckerboardPainter oldDelegate) {
    return oldDelegate.paperColor != paperColor ||
        oldDelegate.squareColor != squareColor;
  }
}
