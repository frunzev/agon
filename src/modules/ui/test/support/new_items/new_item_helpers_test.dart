import 'package:agent_orchestration/features/projects/add_project/project_text.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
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
