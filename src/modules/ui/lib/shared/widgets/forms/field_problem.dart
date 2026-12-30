import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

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
