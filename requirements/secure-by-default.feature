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

    @runner
    Scenario: The sites of an agent that is not offered stay closed
      Given the runner "office-pc" was just paired with no settings changed
      Then the agents on "office-pc" can reach the sites of "Claude Code"
      And the agents on "office-pc" can reach the sites of "Codex"
      But the agents on "office-pc" cannot reach the sites of "Gemini CLI"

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
