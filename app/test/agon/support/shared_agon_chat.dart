import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_session.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/agon_item_arguments.dart';
import '../../support/app_harness.dart';
import '../../support/fakes.dart';
import '../../support/gallery/gallery_moments.dart';
import '../../support/scripted_agon.dart';
import 'agon_worker_rig.dart';

const Duration _typingStep = Duration(milliseconds: 500);
const int _typingSteps = 60;

final class SteppingClock implements Clock {
  int _steps = 0;

  @override
  DateTime now() {
    _steps += 1;
    return galleryNow.add(Duration(microseconds: _steps));
  }
}

final class AgonPlace {
  AgonPlace(AppDependencies dependencies)
    : session = AgonSession(dependencies: dependencies);

  final AppNavigation navigation = AppNavigation(initialRoute: agonRigStart);
  final AgonSession session;

  bool get showsWork => navigation.currentRoute != agonRigStart;

  Future<void> write(String text) {
    return session.sendUserMessage(text, navigation: navigation);
  }
}

final class SharedAgonChat {
  SharedAgonChat() {
    _earlierRuleCount = _countRules();
  }

  final ScriptedAgon agon = ScriptedAgon();
  late final AppDependencies dependencies = agon.joinTo(
    replaceRepositories(buildGalleryDependencies(), clock: SteppingClock()),
  );
  late final int _earlierRuleCount;

  FakeAgonRepository get chat {
    return dependencies.agonRepository as FakeAgonRepository;
  }

  int get newRuleCount => _countRules() - _earlierRuleCount;

  Future<void> writeWhileAgonWorks(AgonPlace place, String text) async {
    agon.keepWorking();
    await place.write(text);
  }

  Future<void> answerWithNewRules(WidgetTester tester, int ruleCount) async {
    expect(newRuleCount, 0);
    chat.answerNow(writeRuleAnswer(ruleCount, dependencies));
    await letAgonWork(tester);
  }

  int _countRules() => dependencies.ruleRepository.listRules().length;
}

String writeRuleAnswer(int ruleCount, AppDependencies dependencies) {
  return writeAgonReply('On it.', <JsonObject>[
    for (int rule = 0; rule < ruleCount; rule += 1)
      <String, Object?>{
        'command': 'create_rule',
        ...buildAgonItemArguments(
          kind: AgonItemKind.rule,
          title: 'Rule $rule',
          dependencies: dependencies,
        ),
      },
  ]);
}

Future<void> letAgonWork(WidgetTester tester) async {
  for (int step = 0; step < _typingSteps; step += 1) {
    await tester.pump(_typingStep);
  }
}
