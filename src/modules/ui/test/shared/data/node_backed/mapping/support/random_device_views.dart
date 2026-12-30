import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;

import '../../../../bridge/support/node_json_primitives.dart';
import '../../../../bridge/support/random_catalog_json.dart';

List<node.DeviceView> randomDeviceViews(Random random) {
  return <node.DeviceView>[
    for (final Object? json in randomListOf(random, randomDeviceViewJson))
      node.DeviceView.fromJson(json),
  ];
}
