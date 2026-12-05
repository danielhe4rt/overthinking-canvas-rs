@QST-05
Feature: The agent reads and answers questions
    In order to answer without asking for context again
    As an Agent
    I want each open question with its item, frame and version, and a way to reply

    Background:
        Given the agent calls the MCP with a token of the team "studio"
        And the canvas "2026-12-01-standup" has the title "Stand-up 01/12" and version 1
        And question 7 "why does it have no owner?" is open on "/frames/5/body/0/items/2" of version 1

    @S1 @RN-01 @RN-02 @RN-04
    Scenario: List the open questions with their context
        When the agent calls canvas_questions with no arguments
        Then the result has 1 question with the id 7
        And it has the slug "2026-12-01-standup" and the canvas title "Stand-up 01/12"
        And it has the anchor "/frames/5/body/0/items/2", the frame id "acoes" and a frame title
        And it has the label "Merge plan of the story branch" and the item as it was in version 1
        And it has the latest version 1 and located_in_latest true
        And it has the url "http://127.0.0.1:8090/t/studio/c/2026-12-01-standup?v=1&q=7"

    @S2 @RN-06
    Scenario: Answer a question
        When the agent calls canvas_answer with question_id 7, body "Nobody took it in the stand-up." and version 1
        Then the result has the status "answered" and a reply with the author "agent"
        And question 7 has 1 reply with the body "Nobody took it in the stand-up." and the version 1

    @S3 @RN-02 @RN-03
    Scenario: Filter by canvas and by status
        Given the agent answered question 7
        When the agent calls canvas_questions with the slug "2026-12-01-standup"
        Then the result is empty
        When the agent calls canvas_questions with the status "answered"
        Then the result has question 7 with the reply "Nobody took it in the stand-up."

    @S4 @RN-02 @RN-03
    Scenario: Refuse an unknown status or canvas
        When the agent calls canvas_questions with the status "pending"
        Then the tool refuses with "status \"pending\" does not exist. Use open, answered, resolved or all."
        When the agent calls canvas_questions with the slug "2026-12-02-retro"
        Then the tool refuses with "the canvas \"2026-12-02-retro\" does not exist. See canvas_list."

    @S5 @RN-07
    Scenario: Refuse a bad answer
        When the agent calls canvas_answer with question_id 1007 and body "hi"
        Then the tool refuses with "question 1007 does not exist. See canvas_questions."
        When the agent calls canvas_answer with question_id 7 and body "   "
        Then the tool refuses
        When the agent calls canvas_answer with question_id 7, body "hi" and version 9
        Then the tool refuses with "v9 does not exist in this canvas."
        And question 7 has 0 replies

    @S6 @RN-01 @RN-07
    Scenario: The agent of another team cannot see or answer
        Given question 12 is open on a canvas of the team "acme"
        When the agent calls canvas_questions with the status "all"
        Then the result does not have question 12
        When the agent calls canvas_answer with question_id 12 and body "hi"
        Then the tool refuses with "question 12 does not exist. See canvas_questions."

    @S7 @RN-05
    Scenario: Open questions come first
        Given question 8 on "2026-12-01-standup" is answered
        And question 9 on "2026-12-01-standup" is open
        When the agent calls canvas_questions with the status "all"
        Then the questions come in the order 9, 7, 8
