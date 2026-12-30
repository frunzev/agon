import 'dart:math';

import 'package:agent_orchestration/shared/data/node_backed/mapping.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';

const Map<String, String> _shownUnits = <String, String>{
  'h': 'h',
  'm': 'min',
  's': 's',
};
const int _siteCount = 4;

Set<String> _randomSites(Random random) {
  return <String>{
    for (int i = 0; i < _siteCount; i += 1)
      if (random.nextBool()) 'site-$i.co',
  };
}

String? _writeSites(Set<String> sites) {
  if (sites.isEmpty) {
    return null;
  }
  final List<String> quotedSites = <String>[
    for (final String site in sites) '"$site"',
  ];
  return '[${quotedSites.join(', ')}]';
}

void main() {
  test('test_describe_time_limit_property_keeps_the_amount', () {
    final Random random = seededRandom(74301);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int amount = random.nextInt(1000) + 1;
      final String unit = pickOne(random, _shownUnits.keys.toList());

      expect(
        describeTimeLimit('$amount$unit'),
        '$amount ${_shownUnits[unit]}',
      );
    }
  });

  test('test_describe_site_change_property_names_only_moved_sites', () {
    final Random random = seededRandom(74302);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Set<String> before = _randomSites(random);
      final Set<String> after = _randomSites(random);

      final String change = describeSiteChange(
        before: _writeSites(before),
        after: _writeSites(after),
      );

      expect(change, isNotEmpty);
      for (final String site in before.union(after)) {
        final bool hasMoved = before.contains(site) != after.contains(site);
        expect(change.contains(site), hasMoved, reason: change);
      }
    }
  });

  test('test_read_new_sites_property_finds_exactly_the_added_sites', () {
    final Random random = seededRandom(74303);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Set<String> before = _randomSites(random);
      final Set<String> after = _randomSites(random);

      final List<String> newSites = readNewSites(
        describeSiteChange(
          before: _writeSites(before),
          after: _writeSites(after),
        ),
      );

      expect(newSites.toSet(), after.difference(before));
    }
  });
}
