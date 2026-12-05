@CNV-05
Feature: Browse versions and what changed
    In order to know what changed between two publishes
    As a Member
    I want the version history of each canvas

    @S1 @RN-01 @RN-05
    Scenario: Open an older version
        Given the canvas "2026-12-05-standup" has versions 1, 2 and 3
        When a member opens "/t/studio/c/2026-12-05-standup?v=1"
        Then the canvas shows version 1
        And a banner says "You are viewing v1 of 3."
        And the banner links to the latest version

    @S2 @RN-01
    Scenario: The latest version opens by default and a missing one is a 404
        Given the canvas "2026-12-05-standup" has versions 1 and 2
        When a member opens "/t/studio/c/2026-12-05-standup"
        Then the canvas shows version 2 without a banner
        When a member opens "/t/studio/c/2026-12-05-standup?v=9"
        Then the answer is 404

    @S3 @RN-02
    Scenario: The versions panel lists every version
        Given version 1 was published by the agent with no note
        And version 2 was published by "me" with the note "image: Broken login"
        When a member opens the Versions tab
        Then the panel lists "v2" first with the author "me" and the note "image: Broken login"
        And then "v1" with the author "agent" and "No note."

    @S4 @RN-03 @RN-04
    Scenario: A version lists the frames it changed
        Given version 1 has the frames "opening", "thursday", "queue" and "risks"
        When the agent publishes version 2 without "thursday", with a new frame "next" and a new title for "risks"
        Then version 2 has added ["next"], removed ["thursday"] and changed ["risks"]
        And the panel shows "+1 frame", "-1 frame" and "1 changed" for version 2

    @S5 @RN-03 @RN-04
    Scenario: The first version adds every frame and a republish changes none
        Given the agent publishes version 1 with the frames "opening" and "risks"
        Then version 1 has added ["opening", "risks"]
        When the agent publishes the same document again as version 2
        Then version 2 shows "no frame changes"

    @S6 @RN-06
    Scenario: A newer version arrives while I read the latest
        Given a member has version 3 open, and 3 is the latest
        When the agent publishes version 4
        Then within 10 seconds a banner says "v4 is here." with the button "Load v4"
        And the canvas still shows version 3 until the member clicks it

    @S7 @RN-07
    Scenario: The agent reads a version
        Given the canvas "2026-12-05-standup" has version 1 only
        When the agent calls canvas_get with slug "2026-12-05-standup" and version 1
        Then it gets the document of version 1, latest_version 1 and the version list
        When the agent calls canvas_get with version 4
        Then the error is "v4 does not exist in 2026-12-05-standup (the latest is v1)"
