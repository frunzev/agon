import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/rules/unicode_white_space.dart';

const String _blankAnswerProblem = 'Write an answer first';

void refuseBlankAnswer(String answer) {
  if (trimUnicodeWhiteSpace(answer).isEmpty) {
    throw PeopleFacingRefusal(_blankAnswerProblem);
  }
}
