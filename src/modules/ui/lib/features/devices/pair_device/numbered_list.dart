import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:agent_orchestration/shared/widgets/marked_line.dart';
import 'package:flutter/widgets.dart';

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
