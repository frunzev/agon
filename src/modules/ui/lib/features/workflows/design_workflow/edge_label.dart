import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

const int _labelLineCount = 1;
const EdgeInsets _labelPadding = EdgeInsets.symmetric(
  horizontal: AppSpacing.space2,
  vertical: AppSpacing.space1,
);

const TextStyle _labelStyle = TextStyle(
  inherit: false,
  fontFamily: AppFontFamilies.monospace,
  fontFamilyFallback: AppFontFamilies.monospaceFallback,
  fontSize: AppFontSizes.caption,
  fontWeight: AppFontWeights.regular,
  height: AppLineHeights.body,
);

Size measureEdgeLabel(String label) {
  final TextPainter labelText = TextPainter(
    text: TextSpan(text: label, style: _labelStyle),
    textDirection: TextDirection.ltr,
    maxLines: _labelLineCount,
  );
  labelText.layout();
  final Size textSize = labelText.size;
  labelText.dispose();

  return _labelPadding.inflateSize(textSize);
}

class EdgeLabelBox extends StatelessWidget {
  const EdgeLabelBox({required this.label, super.key});

  final String label;

  @override
  Widget build(BuildContext context) {
    return DecoratedBox(
      decoration: BoxDecoration(
        color: context.colors.sunken,
        border: Border.all(color: context.colors.line),
        borderRadius: BorderRadius.circular(AppRadii.pill),
      ),
      child: Padding(
        padding: _labelPadding,
        child: Text(
          label,
          style: _labelStyle.copyWith(color: context.colors.inkMuted),
          maxLines: _labelLineCount,
          textScaler: TextScaler.noScaling,
        ),
      ),
    );
  }
}
