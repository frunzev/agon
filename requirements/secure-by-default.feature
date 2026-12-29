Feature: Secure by default

  Rule: Security is on by default and needs nothing from the user

    @ui
    Scenario: Pairing asks for no keys, certificates or passwords
      Given the client "laptop" is paired
      When the user pairs the runner "office-pc" with a code and a tap on each
      Then "office-pc" is paired
      And the user was never asked for a key, certificate or password

    @runner
    Scenario: The app creates and keeps every key by itself
      Given the runner "office-pc" has secure hardware
      When the runner "office-pc" is paired
      Then its key was made by the app in secure hardware
      And no key file was shown to the user

    @runner
    Scenario: A new runner starts with every protection on
      Given the runner "office-pc" was just paired with no settings changed
      When it runs the task "Fix login"
      Then the agent runs in a sandbox of its own
      And the agent cannot read the home folder of "office-pc"
      And the agent can reach only the allowed hosts

    @ui
    Scenario: The app offers no switch to turn off encryption
      When the user opens every settings screen
      Then no setting turns off encryption or machine checks

    @server
    Scenario: Each run gets a short-lived token by itself
      When the runner "office-pc" starts a run of "Fix login"
      Then the run gets a token for its project's repos only
      And the token stops working when the run ends

    @runner
    Scenario: Secrets in agent logs are hidden by themselves
      Given the agent of "Fix login" prints a GitHub token
      When the user opens the task "Fix login"
      Then the log shows the token as hidden

    @server
    Scenario: The setup code of an app server stays out of its log
      When an app server starts for the first time without a terminal
      Then its log names the file of the setup code
      And its log does not hold the setup code

  Rule: An agent in a container reaches only the allowed hosts

    @runner
    Scenario: An agent in Docker reaches only the allowed hosts
      Given the runner "office-pc" runs agents only "In Docker"
      When it runs the task "Fix login"
      Then the agent can reach only the allowed hosts
      And nothing of the container network is left after the task

    @runner
    Scenario: No agent starts in a container that reaches the whole network
      Given the runner "office-pc" runs agents only "In Docker"
      But its containers cannot be cut off from the network
      When the task "Fix login" starts on it
      Then the agent never starts
      And the task says that the reachable sites cannot be limited

  Rule: A device that goes reads nothing that is written afterwards

    @server
    Scenario: A revoked device cannot read what is written after
      Given "laptop" and "tablet" can read the task "Old plan"
      When the user revokes "tablet"
      And the user writes the task "New plan"
      Then with all it kept "tablet" can read "Old plan" but not "New plan"

    @server
    Scenario: The devices that stay read old and new work
      Given "laptop" and "tablet" can read the task "Old plan"
      When the user revokes "tablet"
      And the user writes the task "New plan"
      Then "laptop" can read "Old plan" and "New plan"

    @server
    Scenario: A device that was off gets the new key when it is back
      Given "laptop" and "tablet" can read the task "Old plan"
      And "laptop" is switched off
      When the user revokes "tablet"
      And the user writes the task "New plan"
      And "laptop" is switched on again
      Then "laptop" can read "Old plan" and "New plan"

    @server
    Scenario: Taking a device out of one workspace changes only its key
      Given "laptop" and "tablet" can read the task "Old plan"
      And "tablet" also uses the workspace "personal"
      When the user takes "tablet" out of the workspace "personal"
      Then only the workspace "personal" has a new key

    @server
    Scenario: A device that leaves by itself leads to a new key
      Given "laptop" and "tablet" can read the task "Old plan"
      When "tablet" leaves its workspace by itself
      And the workspace has a new key a moment later
      And the user writes the task "New plan"
      Then with all it kept "tablet" can read "Old plan" but not "New plan"
