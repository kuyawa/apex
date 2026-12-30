# Messenger: first name yourself once, then join Home on this Wi-Fi.
scene {
    format "page"

    scene "name" {
        when "showing_name"
        screen {
            header {
                label "APEX  /  LOCAL MESSENGER" {
                    format "eyebrow"
                }
                label "Your name in Home" {
                    format "title"
                }
                label "This is how other devices on this Wi-Fi will see you." {
                    format "subtitle"
                }
            }
            textfield {
                bind "name_draft"
                submit "save_name"
                placeholder "Your name"
                format "input"
            }
            row {
                nowrap "true"
                button "Continue" {
                    action "save_name"
                    format "primary_button"
                }
            }
            label { bind "notice" format "notice" }
            footer {
                label "SAVED ON THIS DEVICE  ·  NO ACCOUNT" {
                    format "caption"
                }
            }
        }
    }

    scene "chat" {
        when "showing_chat"
        screen {
            fill "true"
            header {
                label "APEX  /  LOCAL MESSENGER" {
                    format "eyebrow"
                }
                sides {
                    nowrap "true"
                    label "Home" {
                        format "title"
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
                label { bind "presence" format "subtitle" }
            }
            lan "Home" {
                bindings "messages|peers"
                checked "mine"
                action "lan_changed"
            }
            chat {
                bind "messages"
                checked "mine"
                empty "No messages yet. Say hello to Home."
                format "message"
            }
            footer {
                label { bind "notice" format "notice" }
                row {
                    fill "true"
                    nowrap "true"
                    textfield {
                        bind "draft"
                        submit "send_message"
                        placeholder "Message Home"
                        fill "true"
                        format "input"
                    }
                    button "➤" {
                        action "send_message"
                        square "true"
                        format "primary_button"
                    }
                }
                label "LOCAL WI-FI ONLY  ·  NO ACCOUNT  ·  NO HISTORY" {
                    format "caption"
                }
            }
        }
    }
}
