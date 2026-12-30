# AppLayout prototype 0 for the Hello app.
scene {
    format "page"

    sides {
        nowrap "true"
        label " " { }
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

    center {
        label "Hello, World!" {
            format "title"
        }
    }
}
