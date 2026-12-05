@ACC-07
Feature: Invite people to a team by email
    In order to work on canvases with other people
    As an Owner
    I want to invite them by email with a link that only they can use

    @S1 @RN-01 @RN-04 @RN-05
    Scenario: An owner invites an admin by email
        Given I own the team "studio" and the server sends email
        When I invite "Bia@Example.com" as "admin"
        Then a pending invite for "bia@example.com" as admin exists, invited by me
        And "bia@example.com" gets an email with a link that contains "/invites/inv_"
        And the stored invite holds only the hash of the token

    @S2 @RN-05
    Scenario: Without email the page shows the link
        Given the server has no mailer
        When I invite "bia@example.com" as "member"
        Then I see "bia@example.com did not get an email. Send them this link:"
        And I see the invite link

    @S3 @RN-01 @RN-02
    Scenario: Invites that are refused
        Given I am a member of "studio"
        When I invite "x@example.com" as "member"
        Then I get a 403
        Given I am an admin of "studio" and "plain@example.com" is in it
        When I invite "plain@example.com" as "member"
        Then I see "plain@example.com is already in this team."
        When I invite "new@example.com" as "owner"
        Then the form shows an error on "role"

    @S4 @RN-03
    Scenario: A new invite replaces the old link
        Given a pending invite for "bia@example.com" as member with link A
        When I invite "bia@example.com" as admin with link B
        Then link A no longer works
        And link B gives the admin role

    @S5 @RN-07 @RN-08
    Scenario: Only the invited email accepts
        Given a pending invite to "studio" for "bia@example.com" as member
        When "stranger@example.com" accepts the link
        Then they see "This invite is for bia@example.com. Log in with that email to accept it."
        And "stranger@example.com" is not in "studio"
        When "bia@example.com" accepts the link
        Then she goes to "/t/studio" as a member

    @S6 @RN-06
    Scenario: An expired or used link adds nobody
        Given the invite for "bia@example.com" expired 1 minute ago
        When a visitor opens the link
        Then the page shows "This invite no longer works"
        When "bia@example.com" accepts the link
        Then she sees "This invite has expired or was already used. Ask for a new one."
        And "studio" still has the same members

    @S7 @RN-08
    Scenario: A visitor comes back to the invite after sign-up
        Given a pending invite to "studio" for "bia@example.com"
        When a visitor opens the link and signs up as "bia@example.com"
        Then she returns to the invite page
        And she sees "Accept and open Studio"

    @S8 @RN-09
    Scenario: An admin cancels a pending invite
        Given a pending invite for "bia@example.com" in "studio"
        When an admin of "studio" cancels it
        Then I see "Invite canceled."
        And the link shows "This invite no longer works"
