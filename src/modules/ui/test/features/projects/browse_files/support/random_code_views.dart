import 'dart:math';

import 'package:agent_orchestration/shared/content/code_view.dart';
import 'package:agent_orchestration/shared/content/syntax_languages.dart';
import 'package:agent_orchestration/shared/content/text_lines.dart';
import 'package:flutter_test/flutter_test.dart';

import '../shown_code_lines.dart';

typedef ShownRandomCode = ({List<String> lines, List<ShownCodeLine> shown});

Future<ShownRandomCode> _pumpCodeText(
  WidgetTester tester,
  Random random, {
  required String text,
  required SyntaxLanguage? language,
}) async {
  await pumpCodeView(tester, random, CodeView(text: text, language: language));
  return (lines: splitTextLines(text), shown: findShownCodeLines());
}

Future<ShownRandomCode> pumpRandomCode(
  WidgetTester tester,
  Random random, {
  required SyntaxLanguage? language,
}) {
  final String text = randomCode(random);
  return _pumpCodeText(tester, random, text: text, language: language);
}

Future<ShownRandomCode> pumpRandomCodeInRandomLanguage(
  WidgetTester tester,
  Random random,
) {
  final String text = randomCode(random);
  final SyntaxLanguage? language = randomSyntaxLanguage(random);
  return _pumpCodeText(tester, random, text: text, language: language);
}
