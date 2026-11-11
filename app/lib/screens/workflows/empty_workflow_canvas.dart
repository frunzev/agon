import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/screens/new_items/draft_with_agent_button.dart';
import 'package:agent_orchestration/screens/workflow_builder.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';

const String emptyCanvasText =
    'No agents yet. Add an agent, then drag between dots to connect agents.';

class EmptyWorkflowCanvas extends StatelessWidget {
  const EmptyWorkflowCanvas({required this.onDraftingOpened, super.key});

  final VoidCallback onDraftingOpened;

  @override
  Widget build(BuildContext context) {
    return CanvasFrame(
      child: Center(
        child: SingleChildScrollView(
          padding: const EdgeInsets.all(AppSpacing.space4),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: <Widget>[
              const Text(
                emptyCanvasText,
                textAlign: TextAlign.center,
                style: AppTextStyles.bodyMuted,
              ),
              const SizedBox(height: AppSpacing.space3),
              DraftWithAgentButton(onPressed: onDraftingOpened),
            ],
          ),
        ),
      ),
    );
  }
}
