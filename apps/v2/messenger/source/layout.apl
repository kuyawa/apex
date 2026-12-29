# Messenger: one Wi-Fi room called Home. No account, no URL, no history.
scene {
    format "page"

    screen {
        header {
            label "APEX  /  LOCAL MESSENGER  /  HOME" {
                format "eyebrow"
            }
            label "Home" {
                format "title"
            }
            label { bind "presence" format "subtitle" }
        }

        lan "Home" {
            bindings "messages|peers"
            action "lan_changed"
        }

        list {
            bind "messages"
            empty "No messages yet. Say hello to Home."
            format "feed"
        }
        label { bind "notice" format "notice" }

        row {
            textfield {
                bind "draft"
                submit "send_message"
                placeholder "Message Home"
                fill "true"
                format "input"
            }
            button "Send" {
                action "send_message"
                format "primary_button"
            }
        }
        label "Messages stay on this Wi-Fi and only exist while Messenger is open." {
            format "caption"
        }

        footer {
            label "LOCAL WI-FI ONLY  ·  NO ACCOUNT  ·  NO HISTORY" {
                format "caption"
            }
        }
    }
}
