# AppLayout for Tic-Tac-Toe: a nowrap 3×3 board of equal square cells.
scene {
    format "page"

    screen {
        header {
            sides {
                nowrap "true"
                label "APEX  /  GAME 01" {
                    format "eyebrow"
                }
                row {
                    fit "true"
                    nowrap "true"
                    button "Theme" {
                        action "apex.theme.cycle"
                        icon "theme"
                        format "theme_icon"
                    }
                    button "High contrast" {
                        action "apex.theme.toggle_contrast"
                        icon "contrast"
                        format "theme_icon"
                    }
                }
            }
            label "Tic-Tac-Toe" {
                format "title"
            }
            label "Two players. One device. Three in a row wins." {
                format "subtitle"
            }
        }

        stack {
            label "TURN" {
                format "caption"
            }
            label {
                bind "status"
                format "status"
            }
        }

        row {
            nowrap "true"
            fill "true"
            button {
                bind "c0"
                action "play0"
                enabled "e0"
                fill "true"
                square "true"
                format "cell"
            }
            button {
                bind "c1"
                action "play1"
                enabled "e1"
                fill "true"
                square "true"
                format "cell"
            }
            button {
                bind "c2"
                action "play2"
                enabled "e2"
                fill "true"
                square "true"
                format "cell"
            }
        }

        row {
            nowrap "true"
            fill "true"
            button {
                bind "c3"
                action "play3"
                enabled "e3"
                fill "true"
                square "true"
                format "cell"
            }
            button {
                bind "c4"
                action "play4"
                enabled "e4"
                fill "true"
                square "true"
                format "cell"
            }
            button {
                bind "c5"
                action "play5"
                enabled "e5"
                fill "true"
                square "true"
                format "cell"
            }
        }

        row {
            nowrap "true"
            fill "true"
            button {
                bind "c6"
                action "play6"
                enabled "e6"
                fill "true"
                square "true"
                format "cell"
            }
            button {
                bind "c7"
                action "play7"
                enabled "e7"
                fill "true"
                square "true"
                format "cell"
            }
            button {
                bind "c8"
                action "play8"
                enabled "e8"
                fill "true"
                square "true"
                format "cell"
            }
        }

        row {
            nowrap "true"
            fill "true"
            button "New round" {
                action "new_round"
                fill "true"
                format "control"
            }
            button "Reset scores" {
                action "reset_scores"
                fill "true"
                format "control_alt"
            }
        }

        row {
            nowrap "true"
            fill "true"
            label "X" {
                format "x_mark"
            }
            label {
                bind "x_wins"
                format "score"
            }
            label "WINS" {
                format "score_label"
            }
            label "·" {
                format "score_label"
            }
            label "O" {
                format "o_mark"
            }
            label {
                bind "o_wins"
                format "score"
            }
            label "WINS" {
                format "score_label"
            }
            label "·" {
                format "score_label"
            }
            label "DRAWS" {
                format "score_label"
            }
            label {
                bind "draws"
                format "score"
            }
        }

        label "Tap an empty square. X always starts." {
            format "hint"
        }

        footer {
            format "footer"
            sides {
                label "NO PERMISSIONS REQUESTED" {
                    format "safe"
                }
                label "V0.1.0  ·  NO SAVE NEEDED" {
                    format "footer_hint"
                }
            }
        }
    }
}
