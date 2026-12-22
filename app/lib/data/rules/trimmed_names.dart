import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/rules/naming.dart';

String requireValidTrimmedName(String name) {
  final String trimmedName = name.trim();
  final String? nameProblem = describeNameProblem(trimmedName);
  if (nameProblem != null) {
    throw PeopleFacingRefusal(nameProblem);
  }

  return trimmedName;
}
