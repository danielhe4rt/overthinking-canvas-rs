@ENG-08
Feature: Image board and lightbox
    In order to keep screenshots next to what they prove
    As a Member
    I want image boards on the canvas and a full-screen gallery

    @S1 @RN-01 @RN-02
    Scenario: A mural in canvas mode and a grid in reading mode
        Given an imageboard with layout "mural" and 3 images with width and height in frame "evidence"
        When the canvas renders
        Then the images show as polaroids with a small rotation that is the same on every load
        And the item 2 has data-anchor ending in "/items/1"
        When the member switches to reading mode
        Then the board is a grid of columns at least 220 px wide

    @S2 @RN-03
    Scenario: A broken image becomes a placeholder
        Given an image with src "https://files.example.test/missing.png" that returns 404
        When the canvas boots
        Then the image shows "The image did not load" and "files.example.test"
        And the warnings include "image did not load: https://files.example.test/missing.png"

    @S3 @RN-04
    Scenario: Chips name what the image points to
        Given an image pointing to frame "risks" titled "Risks"
        And an image pointing to url "https://docs.example.test/login"
        And an image pointing to anchor "/frames/5/body/0/items/2" with label "SCO-112 owner" in points_to
        When the canvas renders
        Then the first chip reads "→ Risks" and the second reads "→ docs.example.test"
        And the third chip reads "→ SCO-112 owner"

    @S4 @RN-05 @RN-06
    Scenario: Page through every image of the canvas
        Given two imageboards with 2 and 3 images
        When the member clicks the second image of the first board
        Then the lightbox shows "2 / 5" with its caption and chip
        When the member presses the right arrow three times
        Then it shows "5 / 5"
        When the member presses the right arrow again
        Then it shows "1 / 5"
        When the member presses Esc
        Then the lightbox closes and the focus is back on the image

    @S5 @RN-05
    Scenario: A broken image is left out of the gallery
        Given a board with 3 images where the second did not load
        When the member opens the first image
        Then the counter shows "1 / 2"

    @S6 @RN-07
    Scenario: The chip flies to the item
        Given the lightbox shows an image pointing to frame "risks"
        When the member clicks the chip
        Then the lightbox closes and the camera flies to "risks"

    @S7 @RN-08
    Scenario: Paste a screenshot on a board
        Given the member is in the viewer and the frame "evidence" has an imageboard at "/frames/6/body/0"
        When the member hovers that board and presses Ctrl+V with a PNG in the clipboard
        Then the engine sends image with the PNG and target "/frames/6/body/0"
        When the member pastes while typing in a text field
        Then the engine sends nothing

    @S8 @RN-08
    Scenario: Drop files on the canvas
        Given the member is in the viewer
        When the member drags a PNG and a PDF over the board at "/frames/6/body/0"
        Then the overlay "Drop to add to the image board" shows and the board is highlighted
        When the member drops them
        Then the engine sends one image message with the PNG and target "/frames/6/body/0"
        When the member drops only a PDF on empty paper
        Then the toast says "Images only: png, jpg, gif, or webp"
