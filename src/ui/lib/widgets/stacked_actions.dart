import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/gaps.dart';

class StackedActions extends StatelessWidget {
  const StackedActions({required this.actions, super.key});

  final List<Widget> actions;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: spaceVertically(actions.reversed.toList(), AppSpacing.space2),
    );
  }
}
