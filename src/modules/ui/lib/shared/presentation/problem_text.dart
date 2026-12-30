import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/unicode_white_space.dart';
import 'package:agent_orchestration/shared/presentation/run_text.dart';

const List<String> _sentenceOpeners = <String>[
  'a',
  'an',
  'another',
  'could',
  'every',
  'it',
  'its',
  'more',
  'no',
  'nobody',
  'one',
  'only',
  'the',
  'there',
  'this',
  'two',
];
final RegExp _sentenceStart = RegExp('^(${_sentenceOpeners.join('|')}) ');

String? describeProblemForPeople(Object problem) {
  if (problem is RecordNotFound) {
    return 'The ${problem.kind} was not found';
  }
  if (problem is! PeopleFacingRefusal) {
    return null;
  }

  final String message = problem.message;
  final bool isBlank = trimUnicodeWhiteSpace(message).isEmpty;
  if (isBlank) {
    return null;
  }
  if (message.startsWith(_sentenceStart)) {
    return capitalizeFirstLetter(message);
  }
  return message;
}
