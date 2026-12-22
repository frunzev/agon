import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/presentation/scope_catalog.dart';
import 'package:agent_orchestration/screens/shared/scope_fields.dart';
import 'package:agent_orchestration/screens/shared/scope_selection.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';
import 'package:agent_orchestration/widgets/forms/removable_tag.dart';
import 'package:agent_orchestration/widgets/forms/tag_input_field.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_scope_catalogs.dart';
import '../../../support/widget_harness.dart';
import 'random_scope_selections.dart';

const String scopeWorkspacesLabel = 'Workspaces';
const String scopeProjectsLabel = 'Projects';

typedef FieldsScene = ({
  ScopeCatalog catalog,
  ScopeSelection selection,
  List<ScopeSelection> changes,
});

typedef ScopeFieldBuilder = Widget Function({
  required ScopeCatalog catalog,
  required ScopeSelection selection,
  required ValueChanged<ScopeSelection> onChanged,
});

FieldsScene randomFieldsScene(Random random) {
  final ScopeCatalog catalog = randomScopeCatalog(random);
  final ScopeSelection selection = randomSelectionIn(random, catalog);
  final List<ScopeSelection> changes = <ScopeSelection>[];
  return (catalog: catalog, selection: selection, changes: changes);
}

Iterable<FieldsScene> generateFieldsScenes(Random random) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    yield randomFieldsScene(random);
  }
}

Future<void> pumpFieldAtRandomWidth(
  WidgetTester tester,
  Random random,
  Widget field,
) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: randomWidth(random, least: narrowestWidth, most: widestWidth),
    child: field,
  );
}

Future<FieldsScene> pumpRandomScopeField(
  WidgetTester tester,
  Random random,
  ScopeFieldBuilder buildField,
) async {
  final FieldsScene scene = randomFieldsScene(random);
  final Widget field = buildField(
    catalog: scene.catalog,
    selection: scene.selection,
    onChanged: scene.changes.add,
  );
  await pumpFieldAtRandomWidth(tester, random, field);
  return scene;
}

Future<FieldsScene> pumpRandomScopeFields(WidgetTester tester, Random random) {
  return pumpRandomScopeField(tester, random, ScopeFields.new);
}

Finder findInScopeField(String label, Type type) {
  return find.descendant(
    of: find.byWidgetPredicate(
      (Widget widget) => widget is FormFieldBlock && widget.label == label,
    ),
    matching: find.byType(type),
  );
}

void addFieldsTag(WidgetTester tester, String label, String name) {
  final TagInputField field = tester.widget<TagInputField>(
    findInScopeField(label, TagInputField),
  );
  field.onTagAdded(name);
}

void removeFieldsTag(WidgetTester tester, String label, String name) {
  final RemovableTag tag = tester
      .widgetList<RemovableTag>(findInScopeField(label, RemovableTag))
      .firstWhere((RemovableTag candidate) => candidate.label == name);
  tag.onRemoved(tag.label);
}

List<String> readShownWorkspaceTags(WidgetTester tester) {
  final List<String> tags = <String>[];
  for (final RemovableTag tag in tester.widgetList<RemovableTag>(
    findInScopeField(scopeWorkspacesLabel, RemovableTag),
  )) {
    tags.add(tag.label);
  }
  return tags;
}
