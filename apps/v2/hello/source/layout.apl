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
                action "__theme_cycle"
                icon "theme"
                format "theme_icon"
            }
            button "High contrast" {
                action "__contrast_toggle"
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
