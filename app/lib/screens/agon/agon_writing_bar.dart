import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/agon/agon_stage.dart';
import 'package:agent_orchestration/screens/agon/typed_text.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';

const String agonWritingText = 'Agon is writing to this agent…';

class AgonWritingBar extends StatelessWidget {
  const AgonWritingBar({required this.stage, super.key});

  final AgonStage stage;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(listenable: stage, builder: _buildBar);
  }

  Widget _buildBar(BuildContext context, Widget? _) {
    final String? taskMessage = stage.taskMessage;
    if (taskMessage == null) {
      return const SizedBox.shrink();
    }

    return Container(
      padding: const EdgeInsets.all(AppSpacing.space4),
      color: AppColors.actionTint,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          const Text(agonWritingText, style: AppTextStyles.smallMuted),
          TypedText(taskMessage),
        ],
      ),
    );
  }
}
