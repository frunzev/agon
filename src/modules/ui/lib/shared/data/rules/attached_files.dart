import 'package:agent_orchestration/shared/data/models/attached_file.dart';

const String _heading = 'Attached files:';
final RegExp _filesPattern = RegExp(
  r'(?:^|\n\n)Attached files:((?:\n- .+ \(agon-file:[0-9a-f-]{36}\))+)$',
);
final RegExp _filePattern = RegExp(
  r'^- (.+) \(agon-file:([0-9a-f-]{36})\)$',
  multiLine: true,
);

typedef MessageContent = ({String text, List<AttachedFile> files});

String writeAttachedFiles({
  required String text,
  required List<AttachedFile> files,
}) {
  if (files.isEmpty) {
    return text;
  }

  final String section = <String>[
    _heading,
    for (final AttachedFile file in files)
      '- ${file.name} (agon-file:${file.id})',
  ].join('\n');
  return text.isEmpty ? section : '$text\n\n$section';
}

MessageContent readAttachedFiles(String message) {
  final RegExpMatch? section = _filesPattern.firstMatch(message);
  if (section == null) {
    return (text: message, files: const <AttachedFile>[]);
  }

  return (
    text: message.substring(0, section.start),
    files: <AttachedFile>[
      for (final RegExpMatch line in _filePattern.allMatches(section[1]!))
        AttachedFile(id: line[2]!, name: line[1]!),
    ],
  );
}
