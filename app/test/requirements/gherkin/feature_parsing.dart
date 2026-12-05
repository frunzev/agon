import 'dart:convert';

import 'feature_model.dart';
import 'feature_parser.dart';
import 'located_problem.dart';
import 'parse_problem.dart';

Feature parseFeature(String text, {required String fileLabel}) {
  final List<String> textLines = const LineSplitter().convert(text);
  final FeatureParser parser = FeatureParser();

  try {
    for (int index = 0; index < textLines.length; index += 1) {
      parser.readLine((number: index + 1, text: textLines[index]));
    }
    return parser.finish();
  } on LocatedProblem catch (located) {
    throw FeatureParseError(
      file: fileLabel,
      line: located.line,
      problem: located.problem,
    );
  }
}
