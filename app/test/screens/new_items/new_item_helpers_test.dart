import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/screens/projects/project_text.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test(
    'test_describe_agent_access_choice_title_property_every_access_has_one',
    () {
      for (final AgentAccess access in AgentAccess.values) {
        expect(describeAgentAccess(access), isNotEmpty);
      }
    },
  );
}
