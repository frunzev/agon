Feature: Projects

  Rule: A project has its own page of rules

    @ui
    Scenario: The rules of a project open from the project
      Given the project "api" follows 3 rules
      When the user opens the rules from the project "api"
      Then the app shows only rules that agents follow in "api"
      And the section "Projects" stays open

    @ui
    Scenario: Rules of one project are apart from rules of all projects
      Given the rule "Use the style guide" is only for the project "api"
      And the rule "Never push to main" is for all projects
      When the user opens the rules from the project "api"
      Then "Use the style guide" is listed under "Only api"
      And "Never push to main" is listed under "From all projects"

    @ui
    Scenario: A project's own rule is turned off from its page
      Given the rule "Use the style guide" is only for the project "api"
      When the user turns "Use the style guide" off on that page
      Then agents of "api" no longer follow "Use the style guide"

    @ui
    Scenario: Another project's rule is not shown
      Given the rule "Use British spelling" is only for the project "docs"
      When the user opens the rules from the project "api"
      Then the page does not show "Use British spelling"

    @ui
    Scenario: The project page names its rules in one row
      Given the project "api" has 3 rules on and 1 rule off
      When the user opens the project "api"
      Then the page shows one row "Rules" with "3 on, 1 off"
