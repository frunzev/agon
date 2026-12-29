Feature: Settings

  Rule: The user decides for each workspace whether agents ask first

    @ui
    Scenario: Agents ask before risky actions
      Given the user chose "Auto" for the agents of "acme"
      When the user chooses "Ask me" in the settings of "acme"
      Then agents of "acme" ask before risky actions

    @ui
    Scenario: Agents act on their own again
      Given the user chose "Ask me" for the agents of "acme"
      When the user chooses "Auto" in the settings of "acme"
      Then agents of "acme" act without asking

    @ui
    Scenario: The choice of one workspace leaves the others as they are
      Given the user chose "Auto" for the agents of "personal"
      When the user chooses "Ask me" in the settings of "acme"
      Then agents of "personal" act without asking

  Rule: The user decides whether the app opens at login

    @ui
    Scenario: The app opens at login
      Given this computer runs tasks and the app does not open at login
      When the user switches start at login in the settings
      Then the app opens at login

    @ui
    Scenario: The app no longer opens at login
      Given this computer runs tasks and the app opens at login
      When the user switches start at login in the settings
      Then the app does not open at login

    @ui
    Scenario: A computer that runs no tasks has no such choice
      Given this computer runs no tasks
      When the user opens the settings of this computer
      Then the page does not offer start at login

  Rule: The user decides what others may do on this computer

    @ui
    Scenario Outline: A permission of this computer is off until the user turns it on
      Given the user opened the permissions of this computer
      And "<permission>" is off there
      When the user turns "<permission>" on
      Then "<permission>" is on the next time the user opens the permissions

      Examples:
        | permission                             |
        | Let agents open pages in your browser  |
        | Let other devices open a terminal here |

    @ui
    Scenario: A computer that runs no tasks has no such permissions
      Given this computer runs no tasks
      When the user opens the settings of this computer
      Then the page shows no permissions of this computer
