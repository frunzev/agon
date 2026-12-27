import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/widgets/empty_state_frame.dart';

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
      children: <Widget>[Text(message), ?action],
    );
  }
}
