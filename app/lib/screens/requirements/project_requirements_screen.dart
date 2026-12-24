import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/repository/file_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/requirement_review_repository.dart';
import 'package:agent_orchestration/screens/requirements/requirements_board.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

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
