@ACC-08
Feature: Create and revoke agent tokens for a team
    In order to let Claude Code publish into the right team
    As a Member
    I want a token that speaks for me in one team

    @S1 @RN-01 @RN-02
    Scenario: Create a token and see it once
        Given I am a member of "acme"
        When I create the token "laptop" on "/t/acme/settings/agent"
        Then I see a token that starts with "oc_"
        And I see a command that starts with "claude mcp add --transport http overthinking-canvas"
        And the stored token keeps its last four characters and not the plain text

    @S2 @RN-03
    Scenario: The Agent page lists only my tokens
        Given I have the token "laptop" in "studio"
        And "plain@example.com" has the token "theirs" in "studio"
        When I open "/t/studio/settings/agent"
        Then I see 1 token, "laptop"
        And I see the MCP address "http://127.0.0.1:8090/api/mcp"

    @S3 @RN-04
    Scenario: Only the creator revokes a token
        Given I have the token "laptop" in "studio"
        When "plain@example.com" revokes it
        Then the request answers 404
        When I revoke it
        Then I see "Token revoked. Agents using it stop working now."
        And the token no longer opens the MCP

    @S4 @RN-05
    Scenario: A call updates the last use of the token
        Given I have the token "laptop" in "studio" that was never used
        When an agent calls "canvas_list" with it
        Then the Agent page shows a last use for "laptop"

    @S5 @RN-05
    Scenario: A token without a membership behind it is refused
        Given "plain@example.com" has the token "laptop" in "studio"
        And the membership of "plain@example.com" in "studio" no longer exists
        When an agent calls "canvas_list" with the token "laptop"
        Then it gets 401
