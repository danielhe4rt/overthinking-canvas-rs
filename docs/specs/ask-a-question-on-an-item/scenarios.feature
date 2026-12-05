@QST-01
Feature: Ask a question on an item
    In order to get an answer about one exact item
    As a Member
    I want my question pinned to the item and the version where I asked it

    Background:
        Given the team "studio" has the canvas "2026-12-01-standup" at version 1
        And frame 5 of version 1 has the id "acoes"
        And item "/frames/5/body/0/items/2" is the action "Merge plan of the story branch"

    @S1 @RN-01 @RN-04 @RN-05 @RN-07
    Scenario: Pin a question on an action
        Given Ana is a member of "studio"
        When Ana asks "why does it have no owner?" on "/frames/5/body/0/items/2" of version 1
        Then the canvas has 1 question
        And the question has the anchor "/frames/5/body/0/items/2" and the frame id "acoes"
        And the question has the label "Merge plan of the story branch"
        And the question keeps a copy of the action as it is in version 1
        And the question has the status "open" and the version number 1

    @S2 @RN-02
    Scenario: Refuse an anchor that does not resolve
        Given Ana is a member of "studio"
        When Ana asks "where is it?" on "/frames/99" of version 1
        Then the question is refused on "anchor"
        When Ana asks "where is it?" on "/meta/title" of version 1
        Then the question is refused on "anchor"
        And the canvas has 0 questions

    @S3 @RN-03
    Scenario: Refuse a missing version or a bad body
        Given Ana is a member of "studio"
        When Ana asks "hi" on "/frames/0" of version 4
        Then the question is refused on "version"
        When Ana asks "   " on "/frames/0" of version 1
        Then the question is refused on "body"
        When Ana asks a body of 4001 characters on "/frames/0" of version 1
        Then the question is refused on "body"
        And the canvas has 0 questions

    @S4 @RN-05
    Scenario: The label sent by the viewer wins
        Given Ana is a member of "studio"
        When Ana asks "and this?" on "/frames/5/body/0/items/2" of version 1 with the label "ACM-112"
        Then the question has the label "ACM-112"

    @S5 @RN-05 @RN-06
    Scenario: Fall back to the frame title and remove markdown
        Given Ana is a member of "studio"
        And frame 0 has the title "Stand-up of 01/12" and no text of its own
        When Ana asks "what is this?" on "/frames/0" of version 1 with the label "  "
        Then the question has the label "Stand-up of 01/12"
        When Ana asks "and this?" on "/frames/0" of version 1 with the label "**My** question"
        Then the question has the label "My question"

    @S6 @RN-06
    Scenario: Cut a long label at 120 characters
        Given Ana is a member of "studio"
        And item "/frames/1/body/0/items/0" has a text of 200 characters
        When Ana asks "too long?" on "/frames/1/body/0/items/0" of version 1
        Then the question label has 120 characters and ends with "…"

    @S7 @RN-08
    Scenario: A person of another team cannot ask
        Given Bruno is a member of the team "acme" only
        When Bruno asks "can I see this?" on "/frames/5/body/0/items/2" of version 1
        Then Bruno gets a 404
        And the canvas has 0 questions
