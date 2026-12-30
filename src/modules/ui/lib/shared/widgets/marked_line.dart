import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter/widgets.dart';

class MarkedLine extends StatelessWidget {
  const MarkedLine({required this.marker, required this.child, super.key});

  final Widget marker;
  final Widget child;

  @override
  Widget build(BuildContext context) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space1,
      children: <Widget>[
        SizedBox(
          width: AppSpacing.space5 - AppSpacing.space1,
          child: OverflowBox(
            alignment: Alignment.centerRight,
            minWidth: 0,
            maxWidth: double.infinity,
            fit: OverflowBoxFit.deferToChild,
            child: marker,
          ),
        ),
        Expanded(child: child),
      ],
    );
  }
}
