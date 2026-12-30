import 'package:agent_orchestration/features/agents/talk_with_agon/typed_text.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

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
      color: context.colors.actionTint,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: <Widget>[
          Text(agonWritingText, style: context.textStyles.smallMuted),
          TypedText(taskMessage),
        ],
      ),
    );
  }
}
