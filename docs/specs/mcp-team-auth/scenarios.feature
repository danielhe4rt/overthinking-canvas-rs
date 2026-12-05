@MCP-02
Feature: Team token auth and scoping for the MCP
    In order to keep the canvases of each team apart
    As an Agent
    I want every MCP call to work inside the team of my token

    Background:
        Given the team "studio" has the canvas "2026-12-01-standup"
        And the team "acme" has no canvas
        And the owner of "acme" has the token "oc_acme_example" named "claude"

    @S1 @RN-02
    Scenario: A remote request without a token is refused
        Given MCP_LOCAL_FILES is false
        When the agent calls "canvas_list" without an Authorization header
        Then the response is 401
        And the header WWW-Authenticate is "Bearer realm=\"overthinking-canvas\""
        And the body says to create a token in the team settings, under Agent

    @S2 @RN-02
    Scenario: An unknown token is refused
        Given MCP_LOCAL_FILES is false
        When the agent calls "canvas_list" with the token "oc_not-a-real-token"
        Then the response is 401

    @S3 @RN-03
    Scenario: A token stops working when its user leaves the team
        Given the member "plain@example.com" of "studio" has the token "oc_plain_example"
        When "plain@example.com" leaves the team "studio"
        And the agent calls "canvas_list" with the token "oc_plain_example"
        Then the response is 401

    @S4 @RN-01 @RN-05 @RN-07
    Scenario: A token publishes into its own team only
        Given MCP_LOCAL_FILES is false
        When the agent calls "canvas_list" with the token "oc_acme_example"
        Then the result is an empty list
        When the agent publishes a document with date "2026-12-01" and slug "acme-kickoff" with the same token
        Then the canvas "2026-12-01-acme-kickoff" belongs to the team "acme"
        And the url is "http://127.0.0.1:8090/t/acme/c/2026-12-01-acme-kickoff"

    @S5 @RN-05
    Scenario: A canvas of another team does not exist for the caller
        When the agent calls "canvas_get" with slug "2026-12-01-standup" and the token "oc_acme_example"
        Then the result has isError true
        And the error is "the canvas \"2026-12-01-standup\" does not exist. See canvas_list."

    @S6 @RN-05
    Scenario: A question of another team does not exist for the caller
        Given the team "studio" has the open question 7
        When the agent calls "canvas_answer" with question_id 7 and the token "oc_acme_example"
        Then the result has isError true
        And the error is "question 7 does not exist. See canvas_questions."
        And question 7 is still open

    @S7 @RN-04
    Scenario: The local daemon speaks for the local team without a token
        Given MCP_LOCAL_FILES is true
        And MCP_LOCAL_TEAM is "studio"
        When the agent calls "canvas_list" without an Authorization header
        Then the result lists "2026-12-01-standup"
        And initialize says "You work in the team \"studio\"."

    @S8 @RN-06
    Scenario: A remote agent cannot name a server file
        Given MCP_LOCAL_FILES is false
        When the agent calls "canvas_validate" with path "/etc/passwd" and the token "oc_acme_example"
        Then the result has isError true
        And the error is "path names a file on the server, which a remote agent cannot use. Leave it out."
        And tools/list shows "document" and "transcript" for canvas_publish, without "path"
