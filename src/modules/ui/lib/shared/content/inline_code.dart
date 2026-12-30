import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

class InlineCode extends StatelessWidget {
  const InlineCode(this.code, {super.key});

  final String code;

  @override
  Widget build(BuildContext context) {
    return DecoratedBox(
      decoration: BoxDecoration(
        color: context.colors.raised,
        borderRadius: BorderRadius.circular(AppRadii.control),
      ),
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space1),
        child: Text(
          code,
          style: AppTextStyles.monospace.copyWith(
            fontSize: AppFontSizes.small,
            height: kTextHeightNone,
          ),
          textScaler: TextScaler.noScaling,
        ),
      ),
    );
  }
}
