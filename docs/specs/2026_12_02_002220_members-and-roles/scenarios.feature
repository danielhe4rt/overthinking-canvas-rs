@ACC-06
Feature: Change member roles, remove members and leave a team
    In order to keep a team in the right hands
    As a Member
    I want roles that limit who can change the team

    @S1 @RN-01
    Scenario: An admin makes a member an admin
        Given "plain@example.com" is a member of "studio"
        And I am an admin of "studio"
        When I change the role of "plain@example.com" to "admin"
        Then "plain@example.com" is an admin of "studio"
        And I see "Role updated."

    @S2 @RN-02
    Scenario: An admin cannot make an owner or remove one
        Given I am an admin of "studio"
        And "owner@studio.test" is the owner of "studio"
        When I change the role of "plain@example.com" to "owner"
        Then I see "Only owners can change an owner or make someone an owner."
        When I remove "owner@studio.test"
        Then I see the same message
        And "owner@studio.test" is still an owner

    @S3 @RN-03
    Scenario: The last owner cannot step down or leave
        Given "owner@studio.test" is the only owner of "studio"
        When "owner@studio.test" changes their own role to "admin"
        Then they see "A team needs an owner. Make someone else an owner first."
        When "owner@studio.test" leaves "studio"
        Then they see the same message
        And "owner@studio.test" is still the owner

    @S4 @RN-02 @RN-03
    Scenario: With a second owner, an owner steps down
        Given "owner@studio.test" and "second@example.com" are owners of "studio"
        When "owner@studio.test" changes their own role to "admin"
        Then "owner@studio.test" is an admin of "studio"

    @S5 @RN-04
    Scenario: A member cannot remove another person
        Given I am a member of "studio"
        When I remove "bia@example.com" from "studio"
        Then I get a 403
        And "bia@example.com" is still in "studio"

    @S6 @RN-05 @RN-06
    Scenario: A member leaves and loses access and tokens
        Given "plain@example.com" is a member of "studio" with the token "laptop"
        When "plain@example.com" leaves "studio"
        Then they go to "/"
        And "/t/studio" answers 404 to them
        And the token "laptop" no longer opens the MCP

    @S7 @RN-07
    Scenario: The member list puts owners first
        Given "studio" has the member "Zoe", the admin "Bia" and the owner "Caio"
        When I open the members page of "studio"
        Then the list is "Caio", "Bia", "Zoe"
