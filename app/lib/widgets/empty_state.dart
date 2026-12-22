import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/empty_state_frame.dart';

final TextStyle _titleStyle = AppTextStyles.heading.copyWith(
  height: AppLineHeights.body,
);

class EmptyState extends StatelessWidget {
  const EmptyState({
    required this.title,
    required this.message,
    required this.action,
    super.key,
  });

  final String title;
  final String message;
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    return EmptyStateFrame(
      title: title,
      titleStyle: _titleStyle,
      children: <Widget>[Text(message), ?action],
    );
  }
}
