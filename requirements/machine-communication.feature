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

  Rule: A machine joins only after the user confirms the words on both

    @ui
    Scenario: The joining machine asks whether the words match
      Given "laptop" approved the machine "home-pc"
      When "home-pc" shows the four fingerprint words
      Then "home-pc" asks the user whether "laptop" shows the same words
      And "home-pc" has not joined yet

    @ui
    Scenario: Words that differ stop the joining
      Given "home-pc" asks whether the words match
      When the user answers that they differ
      Then "home-pc" does not join
      And "home-pc" keeps nothing of that account

    @runner
    Scenario: A server cannot make a machine join by itself
      Given a false app server tells "home-pc" that it is approved
      When the user has not confirmed the words on "home-pc"
      Then "home-pc" sends that server none of its data

  Rule: A pairing code lets in one machine, once and briefly

    @server
    Scenario: A used pairing code lets in nobody else
      Given "home-pc" asked to join with a pairing code
      When the machine "stranger" uses the same code
      Then "stranger" gets no answer

    @server
    Scenario: An old pairing code lets in nobody
      Given "laptop" showed a pairing code 6 minutes ago
      When "home-pc" uses that code
      Then "home-pc" gets no answer

    @ui
    Scenario: A pairing code is too long to be guessed
      When the user starts to pair a machine on "laptop"
      Then "laptop" shows a code of ten characters in two groups of five

  Rule: Every device proves that a trusted device let it in

    @runner
    Scenario: A device the app server added by itself is refused
      Given the app server lists the device "stranger" as paired
      And no trusted device signed for "stranger"
      When "stranger" connects to the runner "office-pc"
      Then "office-pc" refuses the connection

    @runner
    Scenario: A device whose keys were swapped is refused
      Given "laptop" signed for the keys of "phone"
      When the app server names other keys for "phone"
      Then "office-pc" refuses a connection with those keys

    @runner
    Scenario: The app server cannot turn a client into a runner
      Given "laptop" was let in as a client only
      When the app server lists "laptop" as a runner
      Then "laptop" refuses to work as a runner

  Rule: Only a member lets a device into a workspace

    @runner
    Scenario: A workspace the app server made up is refused
      Given the app server offers "laptop" a workspace with its own key
      When "laptop" reads its account again
      Then "laptop" does not take the workspace

    @runner
    Scenario: A device the app server put into a workspace is refused
      Given no member let the client "guest" into the workspace "work"
      When the app server lists "guest" in the workspace "work"
      And "guest" asks a runner of "work" for a terminal
      Then the runner refuses "guest"

  Rule: A device that cannot prove who let it in is paired again

    @ui
    Scenario: A device from an older version asks to be paired again
      Given "laptop" was paired before devices proved who let them in
      When the user opens the app on "laptop"
      Then the app says to pair "laptop" again
      And it offers to enter a pairing code

    @ui
    Scenario: The message leaves once the device is paired again
      Given the app says to pair "laptop" again
      When a trusted device lets "laptop" in
      Then the app asks for no pairing any more
      And the workspaces of "laptop" are shown

    @ui
    Scenario: The device starts once it can prove who let it in
      Given the app says to pair "laptop" again
      When "laptop" can prove who let it in and the user presses "Try again"
      Then the app asks for no pairing any more
      And the workspaces of "laptop" are shown

  Rule: Data that comes from another device is set aside, never opened

    @runner
    Scenario: A data folder that comes to a new computer stays shut
      Given the data folder of the paired "old-mac" comes to "new-mac"
      When "new-mac" starts with that data folder
      Then the start is refused, the data belongs to another device
      And nothing in the data folder on "new-mac" has changed

    @runner
    Scenario: The new computer is paired as a device of its own
      Given the data folder of the paired "old-mac" comes to "new-mac"
      When the user lets "new-mac" set that data aside
      Then every file of that data is still on "new-mac"
      And "new-mac" is paired as a device of its own
      And "old-mac" is still paired

    @ui
    Scenario: The app says that the data belongs to another device
      Given the data folder on "laptop" comes from another device
      When the user opens the app on "laptop"
      Then the app says that this data belongs to another device
      And it says that pairing "laptop" deletes nothing

    @ui
    Scenario: The data is set aside once the user says so
      Given the app says that this data belongs to another device
      When the user presses "Pair this device"
      Then the app sets the data aside once
      And it deletes nothing

    @ui
    Scenario: Trying again leaves the data where it is
      Given the app says that this data belongs to another device
      When the user presses "Try again"
      Then the app starts again without setting the data aside
      And it deletes nothing

  Rule: The app says plainly when two networks cannot connect

    @ui
    Scenario: The user reads why a machine cannot be reached
      Given a direct link between "laptop" and "office-pc" is impossible
      When the user opens "office-pc" on "laptop"
      Then the app says that these two networks cannot connect
      And it says that both machines connect on the same network

    @ui
    Scenario: The message leaves when the machines can connect again
      Given the app says that "office-pc" cannot be reached
      When "laptop" moves to the network of "office-pc"
      Then the message is gone
      And "office-pc" shows as online

    @ui
    Scenario: The start page names the same network while the server is silent
      Given "phone" cannot reach the app server
      When the user opens the app on "phone"
      Then the app asks "phone" to join the network of the app server

    @ui
    Scenario: The devices name the same network while the server is silent
      Given "phone" cannot reach the app server
      When the user opens the section "Devices" on "phone"
      Then the app asks "phone" to join the network of the app server

  Rule: Machines talk only to each other, with no computer in between

    @runner
    Scenario: Machines on the same network link directly
      Given the client "laptop" and the runner "office-pc" share a network
      When "laptop" connects to "office-pc"
      Then the connection is direct

    @link
    Scenario: A link between machines on one network never leaves it
      Given the client "laptop" and the runner "office-pc" share a network
      And "office-pc" also has an address outside that network
      When "laptop" connects to "office-pc"
      Then "laptop" uses only the address on the shared network
      And the link is encrypted

    @link
    Scenario: A blocked link fails and nothing goes to another computer
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And a direct link between them is blocked
      When "laptop" connects to "office-pc"
      Then the connection fails
      And "laptop" sent nothing to any other computer

    @link
    Scenario: The address a machine shares names only that machine
      Given the runner "office-pc" is on the network "office"
      When "office-pc" shares its address
      Then every place in the address belongs to "office-pc"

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

    @ui
    Scenario: A terminal opens on a runner on another network
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      When the user opens a terminal on "office-pc"
      Then the terminal of "office-pc" accepts commands

  Rule: A machine connects across networks only while the user allows it

    @ui
    Scenario: The user turns connecting across networks off
      Given "Connect across networks" is on in the settings of "laptop"
      When the user turns it off
      Then the settings of "laptop" show it off
      And it is still off after "laptop" restarts

    @link
    Scenario: While it is off a machine writes to no other network
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And "laptop" does not connect across networks
      When "laptop" connects to "office-pc"
      Then the connection fails
      And "laptop" sent nothing outside the network "cafe"

    @link
    Scenario: While it is off a machine answers no other network
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And "office-pc" does not connect across networks
      When "laptop" connects to "office-pc"
      Then the connection fails
      And "office-pc" sent nothing outside the network "office"

    @link
    Scenario: While it is off machines on one network still connect
      Given the client "laptop" and the runner "office-pc" share a network
      And "laptop" does not connect across networks
      When "laptop" connects to "office-pc"
      Then the connection is direct

    @link
    Scenario: Turning it off ends the links to other networks at once
      Given "laptop" and "office-pc" are linked across two networks
      When the user turns connecting across networks off on "office-pc"
      Then nothing more passes between "laptop" and "office-pc"

  Rule: A paired machine links again by itself after changing networks

    @link
    Scenario: A client that moved links to the runner at home
      Given the client "laptop" and the runner "home-pc" are paired
      And "laptop" moved from the network "home" to the network "cafe"
      When "laptop" connects to "home-pc"
      Then "laptop" and "home-pc" are linked
      And the user entered no new code

    @link
    Scenario: A client on a new network for every message is always heard
      Given the client "laptop" and the runner "home-pc" are paired
      When "laptop" sends "one" from the network "cafe"
      And "laptop" sends "two" from the network "train"
      Then "home-pc" received "one" and "two"

    @runner
    Scenario: A machine waits where home routers let its machines in
      Given the runner "home-pc" has an internet address
      When "home-pc" starts
      Then "home-pc" waits for its machines on port 500
      And "home-pc" asked the router for nothing

  Rule: Paired machines stay linked whatever happens on the way

    @doorkeeper
    Scenario: A stranger who copies every message cuts nobody off
      Given "laptop" and "server" are linked
      When a stranger sends copies of every message from many addresses
      Then every word of "laptop" still reaches "server"
      And every word of "server" still reaches "laptop"

    @doorkeeper
    Scenario: A machine that moves during such an attack is found again
      Given a stranger sends copies of every message from many addresses
      When "laptop" moves to another network
      Then "server" is linked to "laptop" again within 2 seconds

    @doorkeeper
    Scenario: A clock that was wrong locks no machine out
      Given the clock of "laptop" was 4 minutes ahead
      When the clock is set right and the app on "laptop" starts again
      Then "server" is linked to "laptop" again within 2 seconds

    @link
    Scenario: A phone whose app slept is linked again
      Given the client "phone" and the runner "home-pc" are paired
      And the system took the connection of "phone" while its app slept
      When "phone" connects to "home-pc"
      Then "phone" and "home-pc" are linked
      And the user entered no new code

  Rule: A machine never answers a stranger

    @link
    Scenario: A stranger's message gets no answer
      Given the runner "home-pc" waits for its machines
      When the machine "stranger" sends "hello" to the address of "home-pc"
      Then "stranger" gets no answer

    @doorkeeper
    Scenario: A recorded message sent again later gets no answer
      Given a listener recorded the first message of "laptop" to "home-pc"
      When the listener sends the same message 6 minutes later
      Then the listener gets no answer

    @link
    Scenario: A link shows a listener neither the machines nor the app
      Given a listener records the link of "laptop" and "home-pc"
      When "laptop" connects to "home-pc"
      Then the listener finds neither machine's key in the link
      And the listener does not find the app's name in the link

    @link
    Scenario: A silent caller keeps nobody else waiting
      Given 20 callers reached "home-pc" and then went silent
      When "laptop" connects to "home-pc"
      Then "laptop" and "home-pc" are linked

  Rule: Every link between machines is end-to-end encrypted and verified

    @runner
    Scenario: A listener on the same network sees only ciphertext
      Given the client "laptop" and the runner "office-pc" share a network
      And a listener on the network records their link
      When "laptop" sends the chat message "use OAuth" to "office-pc"
      Then the listener never sees "use OAuth" in readable form

    @runner
    Scenario: A listener between two networks sees only ciphertext
      Given the client "laptop" is on the network "cafe"
      And the runner "office-pc" is on the network "office"
      And a listener between the networks records their link
      When "laptop" sends the chat message "use OAuth" to "office-pc"
      Then the listener never sees "use OAuth" in readable form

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
