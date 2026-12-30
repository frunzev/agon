import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/log_block.dart';
import 'package:flutter/widgets.dart';

class ToolTextBlock extends StatelessWidget {
  const ToolTextBlock({required this.text, required this.tone, super.key});

  final String text;
  final LineTone tone;

  @override
  Widget build(BuildContext context) {
    return ConstrainedBox(
      constraints: const BoxConstraints(maxHeight: AppSizes.logMaximumHeight),
      child: DecoratedBox(
        decoration: buildCodePanelDecoration(context.colors),
        child: SingleChildScrollView(
          padding: const EdgeInsets.symmetric(
            horizontal: AppSpacing.space4,
            vertical: AppSpacing.space3,
          ),
          child: SizedBox(
            width: double.infinity,
            child: Text(
              text,
              style: context.textStyles.code.copyWith(
                color: tone.colorIn(context.colors),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
