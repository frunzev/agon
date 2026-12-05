import 'parse_problem.dart';

typedef SourceLine = ({int number, String text});

final class LocatedProblem implements Exception {
  const LocatedProblem({required this.line, required this.problem});

  final int line;
  final ParseProblem problem;
}

LocatedProblem unexpectedLine(SourceLine sourceLine) {
  return LocatedProblem(
    line: sourceLine.number,
    problem: UnexpectedLine(text: sourceLine.text.trim()),
  );
}
