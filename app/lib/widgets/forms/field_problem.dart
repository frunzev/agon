import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/theme_context.dart';

class FieldProblem extends StatelessWidget {
  const FieldProblem(this.problem, {super.key});

  final String problem;

  @override
  Widget build(BuildContext context) {
    return Semantics(
      liveRegion: true,
      child: Text(
        problem,
        style: context.textStyles.small.copyWith(color: context.colors.danger),
      ),
    );
  }
}
