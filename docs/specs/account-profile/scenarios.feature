@ACC-02
Feature: Edit the profile and the password
    In order to keep my details and my access right
    As a Member
    I want to change my name, my email and my password

    @S1 @RN-01 @RN-02
    Scenario: Save a new name and email
        Given I am logged in as "ana@example.com" with name "Ana"
        When I save the name " Ana Lima " and the email "Ana.Lima@Example.com"
        Then my name is "Ana Lima"
        And my email is "ana.lima@example.com"
        And I see "Profile saved."

    @S2 @RN-02
    Scenario: The email of another account is refused
        Given I am logged in as "ana@example.com"
        And another account uses "bia@example.com"
        When I save the email "bia@example.com"
        Then the form shows "Another account uses this email." on "email"
        And my email is still "ana@example.com"

    @S3 @RN-03
    Scenario: A wrong current password is refused
        Given I am logged in with the password "old-password"
        When I change the password with the current password "guess" and the new password "new-password-1"
        Then the form shows an error on "current_password"
        And I still log in with "old-password"

    @S4 @RN-03 @RN-04
    Scenario: A new password logs out the other devices
        Given I am logged in on a laptop and on a phone with the password "old-password"
        When I change the password on the laptop to "new-password-1"
        Then I see "Password changed. Other devices were logged out."
        And the laptop is still logged in
        And the phone goes to "/login" on its next request
