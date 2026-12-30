import 'dart:math';

import 'package:agent_orchestration/shared/theme/ringed_field_border.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../data/models/support/value_equality_properties.dart';

const List<Color> _fewColors = <Color>[Color(0xFF112233), Color(0xFF445566)];
const List<double> _fewRadii = <double>[0, 8];
const List<double> _fewWidths = <double>[1, 2];

RingedFieldBorder _randomBorder(Random random) {
  return RingedFieldBorder(
    ringColor: pickOne(random, _fewColors),
    borderRadius: BorderRadius.circular(pickOne(random, _fewRadii)),
    borderSide: BorderSide(
      color: pickOne(random, _fewColors),
      width: pickOne(random, _fewWidths),
    ),
  );
}

void main() {
  testValueEqualityProperties(
    ValueEquality<RingedFieldBorder>(
      typeName: 'ringed_field_border',
      seed: 1500811,
      randomValue: _randomBorder,
      copyValue: (RingedFieldBorder border) => RingedFieldBorder(
        ringColor: border.ringColor,
        borderRadius: border.borderRadius,
        borderSide: border.borderSide,
      ),
      haveSameFields: (RingedFieldBorder first, RingedFieldBorder second) =>
          first.ringColor == second.ringColor &&
          first.borderRadius == second.borderRadius &&
          first.borderSide == second.borderSide,
      otherKinds: const <Object>[
        OutlineInputBorder(gapPadding: 0),
        UnderlineInputBorder(),
      ],
    ),
  );

  test('test_lerp_from_property_the_new_border_shows_at_once', () {
    final Random random = seededRandom(1500821);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RingedFieldBorder shown = _randomBorder(random);
      final RingedFieldBorder next = _randomBorder(random);

      expect(ShapeBorder.lerp(shown, next, random.nextDouble()), same(next));
    }
  });
}
