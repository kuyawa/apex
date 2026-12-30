# Counter v2 — the smallest live proof of the APEX default design system.
scene {
    format "page"

    screen {
        header {
            sides {
                nowrap "true"
                label "APEX  /  COUNTER  /  02" {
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
            label "Counter" {
                format "title"
            }
            label "One live value, three clear actions." {
                format "subtitle"
            }
        }

        stack {
            label "LIVE VALUE" {
                format "value_label"
            }
            label {
                bind "count"
                format "number"
            }
            row {
                nowrap "true"
                fill "true"
                button "−1" {
                    action "decrement"
                    fill "true"
                    format "decrement_button"
                }
                button "Reset" {
                    action "reset"
                    fill "true"
                    format "reset_button"
                }
                button "+1" {
                    action "increment"
                    fill "true"
                    format "increment_button"
                }
            }
            label "−1 subtracts one. Reset returns to zero. +1 adds one." {
                format "caption"
            }
        }

        footer {
            format "footer"
            sides {
                label "NO PERMISSIONS REQUESTED" {
                    format "safe"
                }
                label "V0.2.0  ·  COUNTER  ·  V2" {
                    format "footer_hint"
                }
            }
        }
    }
}
