import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';
import '../../../support/rule_title_white_space_table.dart';
import '../rule_form_probe.dart';

Future<RuleFormProbe> pumpRandomRuleFormWithTypedTitle(
  WidgetTester tester,
  Random random,
  RuleTitleWhiteSpaceTable table,
) async {
  final RuleFormProbe probe = await pumpRuleFormAtRandomWidth(
    tester,
    random,
    initialRule: randomInitialRuleDraft(random, table),
  );
  await enterFieldText(
    tester,
    label: ruleTitleLabel,
    text: randomText(random),
  );
  return probe;
}
