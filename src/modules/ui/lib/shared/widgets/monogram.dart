import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

const double _extent = 18;
const double _fontSize = 10;

class Monogram extends StatelessWidget {
  const Monogram(this.letters, {super.key});

  final String letters;

  @override
  Widget build(BuildContext context) {
    final Color color =
        DefaultTextStyle.of(context).style.color ?? context.colors.ink;

    return Container(
      width: _extent,
      height: _extent,
      alignment: Alignment.center,
      decoration: BoxDecoration(
        border: Border.all(color: color),
        borderRadius: BorderRadius.circular(AppSpacing.space1),
      ),
      child: Text(
        letters,
        textScaler: TextScaler.noScaling,
        style: TextStyle(
          color: color,
          fontSize: _fontSize,
          fontWeight: AppFontWeights.bold,
          height: 1,
        ),
      ),
    );
  }
}
