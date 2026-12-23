import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/agon/agon_typing.dart';
import 'package:agent_orchestration/widgets/blinking_cursor.dart';

class TypedText extends StatelessWidget {
  TypedText(this.text) : super(key: ValueKey<String>(text));

  final String text;

  @override
  Widget build(BuildContext context) {
    return TweenAnimationBuilder<int>(
      tween: IntTween(begin: 0, end: text.length),
      duration: measureTyping(text),
      builder: _buildTypedPart,
    );
  }

  Widget _buildTypedPart(BuildContext context, int length, Widget? _) {
    if (length == text.length) {
      return Text(text);
    }
    return Text.rich(
      TextSpan(
        children: <InlineSpan>[
          TextSpan(text: text.substring(0, length)),
          const WidgetSpan(child: BlinkingCursor()),
        ],
      ),
    );
  }
}
