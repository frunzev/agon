import 'package:agent_orchestration/shared/widgets/forms/field_problem.dart';
import 'package:agent_orchestration/shared/widgets/forms/form_field_block.dart';
import 'package:flutter/material.dart';

class LabelledTextField extends StatelessWidget {
  const LabelledTextField({
    required this.label,
    required this.controller,
    required this.problem,
    required this.onChanged,
    super.key,
    this.hint,
    this.style,
    this.textAlign = TextAlign.start,
  });

  final String label;
  final TextEditingController controller;
  final String? problem;
  final ValueChanged<String> onChanged;
  final String? hint;
  final TextStyle? style;
  final TextAlign textAlign;

  @override
  Widget build(BuildContext context) {
    final String? shownProblem = problem;

    return FormFieldBlock(
      label: label,
      hint: shownProblem == null ? hint : null,
      children: <Widget>[
        TextField(
          controller: controller,
          style: style,
          textAlign: textAlign,
          autocorrect: false,
          decoration: InputDecoration(
            error: shownProblem == null ? null : const SizedBox.shrink(),
          ),
          onChanged: onChanged,
        ),
        if (shownProblem != null) FieldProblem(shownProblem),
      ],
    );
  }
}
