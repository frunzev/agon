import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';

sealed class AgonTaskView {
  const AgonTaskView();

  String get words;

  String get activity;
}

final class FoundTasks extends AgonTaskView {
  FoundTasks(this.words) {
    if (_listWords(words).isEmpty) {
      throw const FormatException('Searching the tasks needs a text');
    }
  }

  @override
  final String words;

  @override
  String get activity => 'Searching tasks for “$words”';

  bool matches(String title) {
    final String searchedTitle = title.toLowerCase();
    return _listWords(words).every(searchedTitle.contains);
  }

  static List<String> _listWords(String text) {
    return <String>[
      for (final String word in text.toLowerCase().split(' '))
        if (word.trim().isNotEmpty) word.trim(),
    ];
  }
}

final class TasksByProject extends AgonTaskView {
  const TasksByProject();

  @override
  String get words => 'by project';

  @override
  String get activity => 'Grouping tasks by project';
}

AgonTaskView readFoundTasks(JsonObject arguments) {
  return FoundTasks(readField(arguments, 'text', decodeText));
}

AgonTaskView readTasksByProject(JsonObject _) => const TasksByProject();
