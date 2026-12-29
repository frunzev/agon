import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';

class RowActions extends StatelessWidget {
  const RowActions({required this.actions, super.key});

  final List<Widget> actions;

  @override
  Widget build(BuildContext context) {
    return Wrap(
      alignment: WrapAlignment.end,
      runSpacing: AppSpacing.space2,
      children: <Widget>[
        for (int index = 0; index < actions.length; index += 1)
          Padding(
            padding: EdgeInsets.only(left: index == 0 ? 0 : AppSpacing.space2),
            child: actions[index],
          ),
      ],
    );
  }
}
