import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/widgets/gaps.dart';
import 'package:agent_orchestration/widgets/marked_line.dart';

class NumberedList extends StatelessWidget {
  const NumberedList({required this.entries, super.key});

  final List<String> entries;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: spaceVertically(<Widget>[
        for (int index = 0; index < entries.length; index += 1)
          MarkedLine(
            marker: Text('${index + 1}.'),
            child: Text(entries[index]),
          ),
      ], AppSpacing.space2),
    );
  }
}
