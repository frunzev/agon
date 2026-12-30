import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:agent_orchestration/shared/desktop/words/dutch_words.dart';
import 'package:agent_orchestration/shared/desktop/words/english_words.dart';
import 'package:agent_orchestration/shared/desktop/words/french_words.dart';
import 'package:agent_orchestration/shared/desktop/words/german_words.dart';
import 'package:agent_orchestration/shared/desktop/words/italian_words.dart';
import 'package:agent_orchestration/shared/desktop/words/polish_words.dart';
import 'package:agent_orchestration/shared/desktop/words/portuguese_words.dart';
import 'package:agent_orchestration/shared/desktop/words/romanian_words.dart';
import 'package:agent_orchestration/shared/desktop/words/spanish_words.dart';
import 'package:agent_orchestration/shared/desktop/words/words_by_purpose.dart';

const List<WordsByPurpose> wholeWordsByLanguage = <WordsByPurpose>[
  englishWords,
  germanWords,
  frenchWords,
  spanishWords,
  italianWords,
  portugueseWords,
  dutchWords,
  polishWords,
  romanianWords,
];
final Map<StepPurpose, RegExp> _wholeWordPatterns = <StepPurpose, RegExp>{
  for (final StepPurpose purpose in englishWords.keys)
    purpose: _buildWholeWordPattern(purpose),
};

RegExp _buildWholeWordPattern(StepPurpose purpose) {
  final List<String> words = <String>[
    for (final WordsByPurpose language in wholeWordsByLanguage)
      ...language[purpose]!.map(RegExp.escape),
  ];
  return RegExp(
    '(?<![\\p{L}\\p{N}])(${words.join('|')})(?![\\p{L}\\p{N}])',
    unicode: true,
  );
}

StepPurpose? findNamedPurpose(String label) {
  for (final MapEntry<StepPurpose, List<String>> parts
      in englishWordParts.entries) {
    if (parts.value.any(label.contains)) {
      return parts.key;
    }
  }
  for (final MapEntry<StepPurpose, RegExp> words
      in _wholeWordPatterns.entries) {
    if (words.value.hasMatch(label)) {
      return words.key;
    }
  }
  return null;
}
