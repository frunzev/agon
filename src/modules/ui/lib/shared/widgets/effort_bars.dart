import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

const int effortBarCount = 5;
const double _barWidth = 3;
const double _barGap = 2;
const double _barRadius = 1;
const double _tallestBar = AppSpacing.space3;

class EffortBars extends StatelessWidget {
  EffortBars({required this.filledCount, super.key}) {
    if (filledCount < 0 || filledCount > effortBarCount) {
      throw ArgumentError.value(
        filledCount,
        'filledCount',
        'must be between 0 and $effortBarCount',
      );
    }
  }

  final int filledCount;

  @override
  Widget build(BuildContext context) {
    return Row(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.end,
      spacing: _barGap,
      children: <Widget>[
        for (int position = 1; position <= effortBarCount; position += 1)
          Container(
            width: _barWidth,
            height: _tallestBar * position / effortBarCount,
            decoration: BoxDecoration(
              color: position <= filledCount
                  ? context.colors.action
                  : context.colors.lineStrong,
              borderRadius: BorderRadius.circular(_barRadius),
            ),
          ),
      ],
    );
  }
}
