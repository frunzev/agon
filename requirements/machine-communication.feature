Feature: Machine communication

  Rule: Communication between machines is highly secure

    @server
    Scenario: The app server stores task details only as ciphertext
      Given the client "laptop" is paired
      When the user saves the task "Fix login" with the details "use OAuth"
      Then the app server holds the details only as ciphertext
      And the app server data does not contain "use OAuth"

    @server
    Scenario: A request from an unpaired machine is refused
      Given the machine "stranger" was never paired
      When "stranger" asks the app server for the task list
      Then the request is refused with "the device is not paired"

    @server
    Scenario: A request from a revoked machine is refused
      Given the runner "office-pc" is paired
      And the user revokes "office-pc"
      When "office-pc" asks the app server for its next run
      Then the request is refused with "the device has been revoked"

    @server
    Scenario: A request with a forged signature is refused
      Given the client "laptop" is paired
      When a request claiming to be from "laptop" has a wrong signature
      Then the request is refused

    @server
    Scenario: A replayed old request is refused
      Given the client "laptop" sent a signed request 6 minutes ago
      When the same request is sent again
      Then the request is refused

    @server
    Scenario: A machine joins only after approval on a trusted machine
      Given the client "laptop" is paired
      When the machine "home-pc" asks to join with a pairing code
      Then "home-pc" is not paired until "laptop" approves it

    @ui
    Scenario: Both machines show the same fingerprint words when pairing
      Given the client "laptop" is paired
      When the machine "home-pc" asks to join with a pairing code
      Then "laptop" and "home-pc" show the same four fingerprint words

  Rule: Machines communicate across different networks

    @runner
    Scenario: A runner on another network connects with no router setup
      Given the app server is on the network "office"
      And the runner "home-pc" is on the network "home" with no open ports
      When "home-pc" starts
      Then "home-pc" is online on the app server

    @server @runner
    Scenario: A task started on one network runs on another
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      When the user starts the task "Fix login" on "office-pc"
      Then "office-pc" runs "Fix login"
      And "laptop" shows the live log of "Fix login"

    @runner
    Scenario: A blocked direct link falls back to the relay
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And a direct link between them is blocked
      When "laptop" connects to "office-pc"
      Then the connection goes through the relay

    @runner
    Scenario: Machines on the same network link directly
      Given the client "laptop" and the runner "office-pc" share a network
      When "laptop" connects to "office-pc"
      Then the connection is direct

    @ui
    Scenario: A terminal opens on a runner on another network
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      When the user opens a terminal on "office-pc"
      Then the terminal of "office-pc" accepts commands

  Rule: Communication across networks is end-to-end encrypted and verified

    @runner
    Scenario: The relay sees only ciphertext
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And their link goes through the relay
      When "laptop" sends the chat message "use OAuth" to "office-pc"
      Then the relay never receives "use OAuth" in readable form

    @runner
    Scenario: A machine posing with the right address but a wrong key fails
      Given the client "laptop" knows the key of the runner "office-pc"
      And an attacker answers at the address of "office-pc" with another key
      When "laptop" connects to "office-pc"
      Then the connection is refused
      And "laptop" sends nothing to the attacker

    @runner
    Scenario: Being on the same network grants no trust
      Given the machine "stranger" is on the network "office" unpaired
      When "stranger" connects to the runner "office-pc"
      Then the connection is refused

    @runner
    Scenario: A message altered on the way is rejected
      Given the client "laptop" and the runner "office-pc" are linked
      When a message from "laptop" is altered on the way
      Then "office-pc" rejects the message

    @server
    Scenario: An unencrypted address is refused for another network
      Given the app server is on the network "office"
      When the user sets the server address "http://work.example.com"
      Then the address is refused for not being encrypted

  Rule: Zero trust: each machine verifies the other on every connection

    @runner
    Scenario Outline: Both machines prove who they are before any data
      Given the client "laptop" and the runner "office-pc" are paired
      When "<caller>" connects to "<callee>"
      Then "<callee>" verifies the signed key of "<caller>"
      And "<caller>" verifies the signed key of "<callee>"
      And no data flows before both checks pass

      Examples:
        | caller    | callee    |
        | laptop    | office-pc |
        | office-pc | laptop    |

    @runner
    Scenario: Trust is never remembered from an earlier connection
      Given "laptop" connected to "office-pc" yesterday
      When a machine with another key connects as "laptop" today
      Then "office-pc" refuses the connection

    @runner
    Scenario: A machine revoked mid-connection is cut off
      Given the client "laptop" is linked to the runner "office-pc"
      When the user revokes "laptop" from another machine
      Then "office-pc" closes its link to "laptop"

    @runner
    Scenario: A machine with secure hardware but a plain file key is refused
      Given the machine "home-pc" has secure hardware
      And "home-pc" keeps its key in a plain file
      When "home-pc" asks to pair
      Then the pairing is refused

    @runner
    Scenario: A machine without secure hardware pairs with a file key
      Given the machine "build-server" has no secure hardware
      When "build-server" asks to pair
      Then "build-server" is paired with its key in a protected file

    @server
    Scenario: A machine acting outside its role is refused
      Given the runner "office-pc" is paired
      When "office-pc" tries to approve a push
      Then the approval is refused

  Rule: Only the user's client machines can read what agents do

    @server
    Scenario: The app server holds agent logs only as ciphertext
      Given the agent of "Fix login" writes "tests pass" to the log
      When the log reaches the app server
      Then the app server holds the log only as ciphertext
      And the app server data does not contain "tests pass"

    @runner
    Scenario: A client of the workspace can watch the agent live
      Given the task "Fix login" runs on "office-pc" in the workspace "acme"
      And the client "laptop" is in "acme"
      When "laptop" watches the run of "Fix login"
      Then "laptop" sees the agent's live log

    @runner
    Scenario: A runner cannot read another runner's run
      Given the task "Fix login" runs on the runner "office-pc"
      When the runner "home-pc" asks to watch the run of "Fix login"
      Then the request is refused

    @runner
    Scenario: A client outside the workspace cannot read the run
      Given the task "Fix login" runs in the workspace "acme"
      And the client "guest-laptop" is not in "acme"
      When "guest-laptop" asks to watch the run of "Fix login"
      Then the request is refused
