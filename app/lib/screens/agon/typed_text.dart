import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/agon/agon_typing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/blinking_cursor.dart';
import 'package:agent_orchestration/widgets/kept_in_view.dart';

const String _sentenceEnd = '. ';

int _findNewestSentence(String typedPart) {
  final int lastSentenceEnd = typedPart.lastIndexOf(_sentenceEnd);
  if (lastSentenceEnd < 0) {
    return 0;
  }
  return lastSentenceEnd + _sentenceEnd.length;
}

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
    final String typedPart = text.substring(0, length);
    final int newestSentenceStart = _findNewestSentence(typedPart);
    return KeptInView(
      child: Text.rich(
        TextSpan(
          children: <InlineSpan>[
            TextSpan(text: typedPart.substring(0, newestSentenceStart)),
            TextSpan(
              text: typedPart.substring(newestSentenceStart),
              style: TextStyle(backgroundColor: context.colors.actionTint),
            ),
            const WidgetSpan(child: BlinkingCursor()),
          ],
        ),
      ),
    );
  }
}
