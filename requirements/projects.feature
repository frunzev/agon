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

  Rule: A rule leads back to the list it was opened from

    @ui
    Scenario: A rule opened from a project leads back to that project
      Given the rule "Never push to main" is for all projects
      And the user opens the rules from the project "api"
      When the user presses "Never push to main"
      Then the section "Projects" stays open
      And the way back leads to the rules of the project "api"

    @ui
    Scenario: A rule opened from all rules leads back to all rules
      Given the rule "Use the style guide" is only for the project "api"
      And the user opens the page of all rules
      When the user presses "Use the style guide"
      Then the section "Rules" stays open
      And the way back leads to all rules

  Rule: A project shows only the rules it uses

    @ui
    Scenario: A rule that is off stays out of sight
      Given the rule "Use the style guide" is only for the project "api"
      And the rule "Ask before a new package" is off in the project "api"
      When the user opens the rules from the project "api"
      Then "Use the style guide" is listed under "Only api"
      And the page does not show "Ask before a new package"

    @ui
    Scenario: The user asks for the rules that are off
      Given the rule "Ask before a new package" is off in the project "api"
      When the user opens the rules from the project "api"
      And the user presses "Show 1 rule that is off"
      Then "Ask before a new package" is listed under "Only api"

  Rule: Icons on the page of a project open its files and its requirements

    @ui
    Scenario Outline: The page shows an icon and not a word
      When the user opens the project "api"
      Then the page shows "<name>" only as an icon

      Examples:
        | name         |
        | Browse files |
        | Requirements |

    @ui
    Scenario: The icon of the files opens the files of the project
      When the user opens the project "api"
      And the user presses the icon "Browse files"
      Then the app opens the files of the project "api"

    @ui
    Scenario: The icon of the requirements opens those of the project
      When the user opens the project "api"
      And the user presses the icon "Requirements"
      Then the app opens the requirements of the project "api"
