@CNV-03
Feature: Find a canvas in the team list
    In order to find an old canvas in a few seconds
    As a Member
    I want a list I can search and filter

    @S1 @RN-01 @RN-02
    Scenario: The newest date comes first with its counts
        Given the team "studio" has the canvas "Stand-up Dec 1" dated "2026-12-01" with 1 open question
        And the team "studio" has the canvas "Kickoff Acme" dated "2026-12-05"
        When a member opens "/t/studio"
        Then the first card is "Kickoff Acme" with 0 open questions
        And the second card is "Stand-up Dec 1" with 1 open question
        And each card shows its frame count, action count and current version

    @S2 @RN-03
    Scenario: The search narrows the list as I type
        Given the list has "Stand-up Dec 1" and "Kickoff Acme"
        When I type "KICK" in the search
        Then only "Kickoff Acme" is shown
        And the page says "1 of 2 canvases"

    @S3 @RN-04
    Scenario: A filter combines with the search
        Given the list has "Stand-up Dec 1" in the project "acme", "Stand-up Dec 2" in the project "acme" and "Retro Dec 3" in the project "billing"
        When I choose the project "acme" and type "dec 2"
        Then only "Stand-up Dec 2" is shown
        When I click "Clear"
        Then all 3 canvases are shown

    @S4 @RN-05
    Scenario: A new canvas appears without a reload
        Given I have the list open with 2 canvases
        When the agent publishes the canvas "Planning Dec 6"
        Then within 10 seconds the card "Planning Dec 6" appears

    @S5 @RN-06
    Scenario: The empty state
        Given the team "studio" has no canvas
        When a member opens "/t/studio"
        Then the page says "No canvases yet."
        And it links to "Connect an agent to this team"

    @S6 @RN-07
    Scenario: The agent lists and filters
        Given the team has "Stand-up Dec 1" of kind "meeting" in project "acme" and "Kickoff Acme" of kind "kickoff"
        When the agent calls canvas_list with query "KICK"
        Then it gets only "2026-12-01-kickoff" with its URL
        When the agent calls canvas_list with kind "meeting" and project "acme"
        Then it gets only "2026-12-01-standup"

    @S7 @RN-01
    Scenario: Another team stays out of my list
        Given the team "acme" has the canvas "2026-12-05-standup"
        And the team "studio" has no canvas
        When a member of "studio" opens "/t/studio"
        Then the list is empty
        And "/t/acme" answers 404 to that member
