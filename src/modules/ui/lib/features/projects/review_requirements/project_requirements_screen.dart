import 'package:agent_orchestration/features/projects/review_requirements/requirements_board.dart';
import 'package:agent_orchestration/shared/data/repository/file_repository.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/material.dart';

class ProjectRequirementsScreen extends StatelessWidget {
  const ProjectRequirementsScreen({
    required this.route,
    required this.projectRepository,
    required this.fileRepository,
    required this.requirementReviewRepository,
    required this.navigation,
    super.key,
  });

  final ProjectRequirementsRoute route;
  final ProjectRepository projectRepository;
  final FileRepository fileRepository;
  final RequirementReviewRepository requirementReviewRepository;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return RequirementsBoard(
      project: projectRepository.findProject(route.projectId),
      fileRepository: fileRepository,
      requirementReviewRepository: requirementReviewRepository,
      onAskAgon: navigation.askAgonAbout,
      onBack: () => navigation.returnTo(ProjectRoute(route.projectId)),
    );
  }
}
