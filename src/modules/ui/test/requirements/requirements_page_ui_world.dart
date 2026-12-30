import 'package:agent_orchestration/features/projects/review_requirements/requirement_groups.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/projects/browse_files/files_screen_repositories.dart';
import '../features/projects/review_requirements/support/random_requirements.dart';
import '../features/projects/review_requirements/support/requirements_board_rig.dart';
import '../features/projects/review_requirements/support/requirements_screen_rig.dart';
import '../support/app_harness.dart';
import '../support/gallery/gallery_files.dart';
import '../support/gallery/gallery_identifiers.dart';
import 'main_agent_ui_world.dart';

const String _usualPath = 'requirements/tasks.feature';
const String _anyStep = 'When something happens';

final class RequirementsPageUiWorld implements PageUiWorld {
  RequirementsPageUiWorld({required WidgetTester tester})
    : app = MainAgentUiWorld(tester: tester) {
    app.replaceDependencies(
      replaceRepositories(app.dependencies, fileRepository: _files),
    );
  }

  @override
  final MainAgentUiWorld app;
  final Map<String, List<RequirementSample>> _samplesByRepository =
      <String, List<RequirementSample>>{
        galleryAppRepositoryAddress: <RequirementSample>[],
        galleryApiRepositoryAddress: <RequirementSample>[],
      };
  late final ScreenFileRepository _files = ScreenFileRepository(
    buildRequirementFiles(_samplesByRepository),
  );

  WidgetTester get tester => app.tester;

  bool get hasScenarios =>
      _samplesByRepository.values.expand(listScenarios).isNotEmpty;

  RequirementReviewRepository get _reviews =>
      app.dependencies.requirementReviewRepository;

  String findRepositoryAddress(String repositoryPath) {
    return _samplesByRepository.keys.singleWhere(
      (String address) => describeRepositoryPath(address) == repositoryPath,
    );
  }

  void addScenario(
    String title, {
    String step = _anyStep,
    String path = _usualPath,
    AgentFindings findings = AgentFindings.none,
    String repositoryAddress = galleryAppRepositoryAddress,
  }) {
    _samplesByRepository[repositoryAddress]!.add(
      RequirementSample(
        scenario: RequirementScenario(
          path: path,
          name: 'Scenario: $title',
          rule: 'Tasks',
          steps: step,
        ),
        tags: const <String>[],
        findings: findings,
      ),
    );
    _files.answers = buildRequirementFiles(_samplesByRepository);
  }

  void removeScenario(String title) {
    for (final List<RequirementSample> samples
        in _samplesByRepository.values) {
      samples.removeWhere(
        (RequirementSample sample) => sample.scenario.title == title,
      );
    }
    _files.answers = buildRequirementFiles(_samplesByRepository);
  }

  RequirementScenario findScenario(String title) {
    return _samplesByRepository.values
        .expand(listScenarios)
        .singleWhere(
          (RequirementScenario scenario) => scenario.title == title,
        );
  }

  RequirementKey _findKey(String title) {
    return keyForScenario(galleryAppRepositoryAddress, findScenario(title));
  }

  Future<void> approve(String title) {
    return _saveChoice(
      RequirementReviewChoice(
        key: _findKey(title),
        importance: null,
        approved: true,
      ),
    );
  }

  Future<void> setImportance(String title, RequirementImportance importance) {
    return _saveChoice(
      RequirementReviewChoice(
        key: _findKey(title),
        importance: importance,
        approved: false,
      ),
    );
  }

  Future<void> _saveChoice(RequirementReviewChoice choice) {
    return _reviews.saveReview(
      projectId: GalleryProjectIds.acmeApp,
      choice: choice,
    );
  }

  Future<RequirementReviewChoice> readChoice(String title) async {
    final List<RequirementReview> reviews = await _reviews.listReviews(
      GalleryProjectIds.acmeApp,
    );
    final RequirementKey key = _findKey(title);
    return RequirementReviewChoice.from(indexReviews(reviews)[key], key: key);
  }

  Future<void> openPage() async {
    await app.openApp(requirementsRoute);
    await settleBoard(tester);
  }
}
