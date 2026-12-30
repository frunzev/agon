import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/stacked_actions.dart';
import 'package:flutter/widgets.dart';

class StartupChoices extends StatelessWidget {
  const StartupChoices({required this.choices, super.key});

  final List<Widget> choices;

  @override
  Widget build(BuildContext context) {
    if (LayoutSize.of(context).isCompact) {
      return IntrinsicWidth(child: StackedActions(actions: choices));
    }

    return Wrap(
      spacing: AppSpacing.space2,
      runSpacing: AppSpacing.space2,
      children: choices,
    );
  }
}
