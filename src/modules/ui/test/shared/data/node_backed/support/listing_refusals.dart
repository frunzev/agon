import 'dart:math';

import '../../../../support/random_app_server_refusals.dart';
import '../../../../support/random_inputs.dart';

const List<int> _listingRefusalStatuses = <int>[400, 403, 404, 409, 503];

RandomRefusal randomListingRefusal(Random random) {
  final int status = pickOne(random, _listingRefusalStatuses);
  final String reason = 'refused ${randomText(random)}';
  return (
    status: status,
    reason: reason,
    nodeMessage: renderRefusalMessage(status: status, reason: reason),
  );
}
