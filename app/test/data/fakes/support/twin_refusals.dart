import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/repository/record_not_found.dart';

import 'refusals.dart';

typedef TwinRepositoryStep<Repository> = Future<Object?> Function(
  Repository repository,
);

Future<void> expectBothRefuseAlike<Repository>({
  required TwinRepositoryStep<Repository> apply,
  required Repository fake,
  required Repository nodeBacked,
  required RefusalTest isRefusal,
  required String reason,
}) async {
  final bool isFakeRefused = await isRefused(
    () => apply(fake),
    isRefusal: isRefusal,
  );
  final bool isNodeRefused = await isRefused(
    () => apply(nodeBacked),
    isRefusal: isRefusal,
  );

  expect(isFakeRefused, isNodeRefused, reason: reason);
}

bool refusesAsInvalidOrMissing(Object error) {
  return error is ArgumentError ||
      error is StateError ||
      error is RecordNotFound;
}
