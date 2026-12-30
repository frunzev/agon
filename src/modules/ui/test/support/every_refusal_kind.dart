import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/hosting_problem.dart';
import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/device_without_account.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';

import 'random_inputs.dart';

const int _lowestRefusedStatus = 400;
const int _refusedStatusSpan = 200;

List<PeopleFacingRefusal> buildEveryRefusalKind(
  Random random,
  String message,
) {
  final int status = _lowestRefusedStatus + random.nextInt(_refusedStatusSpan);
  return <PeopleFacingRefusal>[
    PeopleFacingRefusal(message),
    AppServerRefusal(status: status, reason: message),
    DeviceWithoutAccount(message),
    HostingProblem(message, kind: null),
    HostingProblem(message, kind: pickOne(random, HostingProblemKind.values)),
  ];
}
