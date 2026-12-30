import 'package:agent_orchestration/shared/widgets/code_block.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'stack_navigation.dart';
import 'stack_waiting.dart';

const String workflowsTitle = 'Workflows';
const String signedLabel = 'Signed';
const String changedNotSignedLabel = 'Changed, not signed';
const String _documentLineBreak = '\n';

Future<void> openWorkflowsSection(WidgetTester tester) {
  return openRailSection(
    tester,
    label: workflowsTitle,
    pageTitle: workflowsTitle,
  );
}

Finder findWorkflowRow(String workflowName) {
  return find.byWidgetPredicate(
    (Widget widget) => widget is ListRowMain && widget.title == workflowName,
  );
}

Finder findWorkflowRowText(String workflowName, String text) {
  return find.descendant(
    of: findWorkflowRow(workflowName),
    matching: find.text(text),
  );
}

Future<void> openWorkflowRow(
  WidgetTester tester, {
  required String workflowName,
  required String signatureLabel,
  required Finder expected,
}) async {
  await waitUntilShown(tester, findWorkflowRow(workflowName));
  await waitUntilShown(tester, find.text(signatureLabel));
  await tapAndWait(
    tester,
    findWorkflowRowText(workflowName, workflowName),
    expected: expected,
  );
}

List<String> readShownCodeLines(WidgetTester tester) {
  final CodeBlock codeBlock = tester.widget<CodeBlock>(find.byType(CodeBlock));
  return <String>[for (final CodeBlockLine line in codeBlock.lines) line.text];
}

List<String> splitDocument(String document) {
  final List<String> lines = document.split(_documentLineBreak);
  if (lines.isNotEmpty && lines.last.isEmpty) {
    lines.removeLast();
  }
  return lines;
}
