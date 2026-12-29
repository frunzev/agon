Feature: Rules

  Rule: A user turns each rule on and off

    @ui
    Scenario: A rule is turned off in the list
      Given the rule "Never push to main" is on
      When the user opens the section "Rules"
      And the user switches the rule "Never push to main"
      Then agents no longer follow "Never push to main"

    @ui
    Scenario: A rule is turned on in the list
      Given the rule "Ask before adding a dependency" is off
      When the user opens the section "Rules"
      And the user switches the rule "Ask before adding a dependency"
      Then agents follow "Ask before adding a dependency"

  Rule: Nothing but Agon stands beside the rules on their pages

    @ui
    Scenario: The list of all rules fills the page
      When the user opens the section "Rules"
      Then the list of rules fills the page

    @ui
    Scenario: The rules of one project fill the page
      When the user opens the rules of the project "api"
      Then the list of rules fills the page
