@QST-02
Feature: Find a question in other versions
    In order to keep my questions on the right item while the canvas changes
    As a Member
    I want each question to show only on the versions that still have its item

    Background:
        Given Ana is a member of the team "studio"
        And the canvas "2026-12-01-standup" has version 1
        And question 7 was asked on version 1 at "/frames/5/body/0/items/2" in the frame "acoes"

    @S1 @RN-01 @RN-02 @RN-04
    Scenario: The question shows on a newer version that keeps the item
        Given version 2 changes only the title of frame 4 to "Risks again"
        When Ana opens the canvas at version 2
        Then the question panel lists question 7 as located
        And the engine shows the badge 1 on "/frames/5/body/0/items/2"

    @S2 @RN-01 @RN-02 @RN-04
    Scenario: The question stays off a version where its frame moved
        Given version 2 swaps frames 4 and 5
        When Ana opens the canvas at version 2
        Then the question panel lists question 7 as not located, asked in version 1
        And the engine shows no badges
        When Ana opens the canvas at version 1
        Then the question panel lists question 7 as located

    @S3 @RN-01 @RN-03
    Scenario: The item was removed in the new version
        Given version 2 keeps frame "acoes" at index 5 with only 2 items
        When Ana opens the canvas at version 2
        And Ana expands question 7
        Then the card says "This item does not exist in this version."
        And the card links to "/t/studio/c/2026-12-01-standup?v=1&q=7"
        And the card has no "Show on canvas" button

    @S4 @RN-02
    Scenario: The panel lists questions of every version, open first
        Given question 8 was asked on version 2 and is resolved
        And question 9 was asked on version 2 and is open
        When Ana opens the canvas at version 1
        Then the question panel lists questions 9 and 7 under "Open"
        And question 8 is under "Resolved"

    @S5 @RN-05
    Scenario: Open a canvas on one question
        When Ana opens "/t/studio/c/2026-12-01-standup?v=1&q=7"
        Then the question panel is open on the "Questions" tab
        And question 7 is expanded
        And the engine flies to "/frames/5/body/0/items/2"

    @S6 @RN-06
    Scenario: Click a badge to see the questions of that item
        Given question 7 is the only question on "/frames/5/body/0/items/2"
        When Ana opens the canvas at version 1
        And Ana clicks the badge on "/frames/5/body/0/items/2"
        Then the panel shows "Questions on this item"
        And question 7 is expanded
