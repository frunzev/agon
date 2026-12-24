import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/code_block.dart';
import 'package:agent_orchestration/widgets/log_block.dart';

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
