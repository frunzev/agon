Feature: Machine roles

  Rule: Any machine can be set up as a runner, a client or both, by app or CLI

    @ui
    Scenario: First launch asks for the machine's role
      Given the app was just installed on "home-pc"
      When the user opens it for the first time
      Then the app asks to choose "Client", "Runner" or "Both"

    @server
    Scenario Outline: A machine is paired with the role chosen for it
      Given the app was just installed on "home-pc"
      When the user chooses "<role>" and pairs "home-pc"
      Then "home-pc" is paired as "<role>"
      And "home-pc" <takes runs>

      Examples:
        | role   | takes runs    |
        | Client | takes no runs |
        | Runner | takes runs    |
        | Both   | takes runs    |

    @ui
    Scenario Outline: Only a client machine shows the app's screens
      Given "home-pc" is paired as "<role>"
      When the user opens the app on "home-pc"
      Then "home-pc" <shows screens>

      Examples:
        | role   | shows screens                |
        | Client | shows tasks and approvals    |
        | Both   | shows tasks and approvals    |
        | Runner | shows only its runner status |

    @runner
    Scenario: A runner keeps working with its window closed
      Given "home-pc" is paired as "Runner"
      When the user closes the app window and later logs in again
      Then the runner on "home-pc" is online and takes runs

    @server
    Scenario: A machine cannot change its own role
      Given "home-pc" is paired as "Runner"
      When "home-pc" claims to be a client
      Then the claim is refused

    @ui
    Scenario: A phone can only be a client
      Given the app was just installed on a phone
      When the user opens it for the first time
      Then the phone is set up as a client without asking

    @cli
    Scenario Outline: The command line sets up a machine with any role
      Given the app was just installed on "home-pc"
      When the user runs the setup command with the role "<role>"
      And the user approves "home-pc" on a paired client
      Then "home-pc" is paired as "<role>"

      Examples:
        | role   |
        | Client |
        | Runner |
        | Both   |

    @cli
    Scenario: The command line works on a machine with no screen
      Given "build-server" has no screen and is reached over SSH
      When the user runs the setup command with the role "Runner"
      And the user approves "build-server" on a paired client
      Then "build-server" is paired as "Runner"

    @cli
    Scenario: The command line shows the fingerprint words to compare
      Given the client "laptop" is paired
      When the user runs the setup command on "home-pc"
      Then the terminal shows the same four fingerprint words as "laptop"

    @cli
    Scenario: An unknown role is refused with the allowed ones
      When the user runs the setup command with the role "Server"
      Then the command fails naming "Client", "Runner" and "Both"
      And nothing is paired
