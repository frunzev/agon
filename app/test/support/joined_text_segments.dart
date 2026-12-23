import 'package:agent_orchestration/widgets/mixed_text.dart';

String joinSegmentTexts(List<TextSegment> segments) {
  final StringBuffer joined = StringBuffer();
  for (final TextSegment segment in segments) {
    joined.write(segment.text);
  }
  return joined.toString();
}
