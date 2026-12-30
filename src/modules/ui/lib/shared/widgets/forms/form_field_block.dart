import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:flutter/widgets.dart';

class FormFieldBlock extends StatelessWidget {
  const FormFieldBlock({
    required this.label,
    required this.children,
    super.key,
    this.hint,
    this.labelAction,
  });

  final String label;
  final List<Widget> children;
  final String? hint;
  final Widget? labelAction;

  @override
  Widget build(BuildContext context) {
    final String? hintText = hint;
    final Widget? action = labelAction;
    final Widget labelText = Text(label, style: context.textStyles.bodyBold);

    return Semantics(
      label: label,
      container: true,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: spaceVertically(<Widget>[
          if (action == null) labelText,
          if (action != null)
            Row(
              mainAxisAlignment: MainAxisAlignment.spaceBetween,
              spacing: AppSpacing.space3,
              children: <Widget>[
                Flexible(child: labelText),
                Flexible(child: action),
              ],
            ),
          ...children,
          if (hintText != null)
            Text(hintText, style: context.textStyles.smallMuted),
        ], AppSpacing.space2),
      ),
    );
  }
}

class FormColumn extends StatelessWidget {
  const FormColumn({required this.children, super.key});

  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    return Align(
      alignment: Alignment.topLeft,
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: AppSizes.measure),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: spaceVertically(children, AppSpacing.space5),
        ),
      ),
    );
  }
}
