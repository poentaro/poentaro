Feature: Preview Screen view

  Background:
    Given a score several A4 pages long is loaded for the Screen view

  Scenario: Screen view shows one page the size of the preview at a time
    Then the preview shows more than 1 page
    When I switch the preview to "screen" view
    Then the preview shows page 1 of more than 1
    And the shown page fills the preview
    And the preview doesn't scroll

  Scenario: The page-turn buttons turn the pages
    When I switch the preview to "screen" view
    And I press the "page-turn-next" button
    Then the preview shows page 2
    When I press the "page-turn-previous" button
    Then the preview shows page 1
    And the "page-turn-previous" button is disabled

  Scenario: Arrow and Page keys turn the pages, as page-turn pedals send them
    When I switch the preview to "screen" view
    And I press "PageDown" outside the editor
    Then the preview shows page 2
    When I press "ArrowRight" outside the editor
    Then the preview shows page 3
    When I press "ArrowLeft" outside the editor
    Then the preview shows page 2

  Scenario: Space turns forward, Shift+Space back, and Home and End go to the ends
    When I switch the preview to "screen" view
    And I press "Space" outside the editor
    Then the preview shows page 2
    When I press "Shift+Space" outside the editor
    Then the preview shows page 1
    When I press "End" outside the editor
    Then the preview shows the last page
    When I press "Home" outside the editor
    Then the preview shows page 1

  Scenario: Space on a focused page-turn button turns one page, not two
    When I switch the preview to "screen" view
    And I press the "page-turn-next" button
    Then the preview shows page 2
    When I press "Space" on the focused control
    Then the preview shows page 3

  Scenario: Arrow keys in the editor move the caret, not the page
    When I switch the preview to "screen" view
    And I put the editor's caret in the first measure
    And I press "ArrowRight" in the editor
    Then the preview shows page 1

  Scenario: The page follows the editor's caret
    When I switch the preview to "screen" view
    And I put the editor's caret in the last measure
    Then the preview shows the last page

  Scenario: Screen view re-wraps the score when the preview narrows
    Given the window is 1600 pixels wide
    When I switch the preview to "screen" view
    And I count the preview's systems
    And the window narrows to 900 pixels
    Then the preview shows more systems than it counted

  Scenario: Zooming in reflows the score across more Screen pages
    Given the window is 900 pixels tall
    When I switch the preview to "screen" view
    Then the shown page fills the preview
    When I count the preview's pages
    And I click "Zoom in" in the preview toolbar
    Then the preview shows more pages than it counted
    And the shown page fills the preview
    And the preview doesn't scroll
    When I count the preview's pages
    And I click "Zoom out" in the preview toolbar
    Then the preview shows fewer pages than it counted

  Scenario: A page taller than the preview shrinks to fit instead of scrolling
    Given the window is 900 pixels tall
    When I switch the preview to "screen" view
    And the window becomes 400 pixels tall
    Then the preview doesn't scroll

  Scenario: A shorter preview splits the score into more pages
    Given the window is 1000 pixels tall
    When I switch the preview to "screen" view
    And I count the preview's pages
    And the window shortens to 600 pixels
    Then the preview shows more pages than it counted

  @default-preview-view
  Scenario: The preview opens in scrolling Screen view
    Then the page view toggle reads "Screen (scroll)"
    And every page shows
    And I can scroll to the bottom of the preview

  Scenario: Screen scrolling is remembered and can switch back to pagination
    When I switch the preview to "screen-scroll" view
    Then every page shows
    And I can scroll to the bottom of the preview
    When I reload the page
    Then the page view toggle reads "Screen (scroll)"
    And every page shows
    When I switch the preview to "screen" view
    Then the preview shows page 1 of more than 1
    And the preview doesn't scroll
    When I reload the page
    Then the page view toggle reads "Screen (pages)"
    And the preview shows page 1 of more than 1

  Scenario: A4 view is remembered after a reload
    When I switch the preview to "pages" view
    Then the preview shows more than 1 page
    And every page shows
    When I reload the page
    Then the page view toggle reads "A4"

  Scenario: The page picker jumps to a page and names each page's sections
    When I switch the preview to "screen" view
    And I open the page picker
    Then the page picker lists page 1 as "Opening…"
    When I pick page 3 from the page picker
    Then the preview shows page 3

  @default-preview-view
  Scenario: A view chosen while A4 was the default no longer applies
    Given the preview was left in A4 view before Screen view became the default
    When I reload the page
    Then the page view toggle reads "Screen (scroll)"

  Scenario: Screen view keeps the toolbar in place when a reveal scrolls
    When I switch the preview to "screen" view
    Then the preview pane itself can't scroll
