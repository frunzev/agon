import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/gaps.dart';

class EmptyStateFrame extends StatelessWidget {
  const EmptyStateFrame({
    required this.title,
    required this.titleStyle,
    required this.children,
    super.key,
  });

  final String title;
  final TextStyle titleStyle;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    return Align(
      alignment: Alignment.topLeft,
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: AppSizes.measure),
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: AppSpacing.space7),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: spaceVertically(<Widget>[
              Semantics(header: true, child: Text(title, style: titleStyle)),
              ...children,
            ], AppSpacing.space3),
          ),
        ),
      ),
    );
  }
}
