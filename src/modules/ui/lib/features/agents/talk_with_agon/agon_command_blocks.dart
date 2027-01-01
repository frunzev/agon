final RegExp _blockStart = RegExp(r'```agon[ \t]*\n');
final RegExp _textOrBlockEnd = RegExp(r'"(?:[^"\\\n]|\\[^\n])*"?|```');
const String _blockEnd = '```';

typedef AgonCommandBlock = ({int start, int end, String commands});

List<AgonCommandBlock> findCommandBlocks(String reply) {
  final List<AgonCommandBlock> blocks = <AgonCommandBlock>[];
  int position = 0;
  while (true) {
    final int start = reply.indexOf(_blockStart, position);
    if (start < 0) {
      return blocks;
    }

    final int commandsStart = _blockStart.matchAsPrefix(reply, start)!.end;
    final Match? end = _textOrBlockEnd
        .allMatches(reply, commandsStart)
        .where((Match found) => found[0] == _blockEnd)
        .firstOrNull;
    if (end == null) {
      return blocks;
    }
    blocks.add((
      start: start,
      end: end.end,
      commands: reply.substring(commandsStart, end.start),
    ));
    position = end.end;
  }
}

String leaveOutCommandBlocks(String reply) {
  final StringBuffer kept = StringBuffer();
  int position = 0;
  for (final AgonCommandBlock block in findCommandBlocks(reply)) {
    kept.write(reply.substring(position, block.start));
    position = block.end;
  }
  return '$kept${reply.substring(position)}';
}
