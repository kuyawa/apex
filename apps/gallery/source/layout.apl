# Gallery: gallery scene + photo viewer scene.
scene {
    format "page"

    scene "gallery" {
        when "showing_gallery"
        screen {
            header {
                label "APEX  /  GALLERY" { format "eyebrow" }
                label "Gallery" { format "title" }
                label "A user-picked photo, decoded and shown with room to breathe." { format "subtitle" }
            }
            label "USER-PICKED FILES ONLY · READ-ONLY · RECENTS ARE IN MEMORY" { format "warning" }
            label { bind "message" format "message" }
            row {
                button "Choose photo" { action "pick_photo" format "primary_button" }
            }
            label "RECENT" { format "section" }
            datatable {
                headers "Recent"
                bindings "recent_labels"
                select "recent_selected"
                onselect "open_recent"
                empty "No recent photos. Choose a photo above."
                format "ledger_table"
            }
            footer {
                format "footer"
                sides {
                    label "FILES YOU CHOOSE ONLY" { format "safe" }
                    label "V0.1.0  ·  NO PHOTO LIBRARY ACCESS" { format "footer_hint" }
                }
            }
        }
    }

    scene "viewer" {
        when "showing_viewer"
        screen {
            header {
                label "APEX  /  GALLERY  /  VIEWER" { format "eyebrow" }
                label { bind "image_meta" format "summary" }
            }
            image { bind "image_path" format "photo" }
            label "Wheel or pinch to zoom · + / − / Fit buttons · scrollbars pan when zoomed." { format "caption" }
            row {
                button "Back to gallery" { action "back_to_gallery" format "quiet_button" }
                button "Choose another photo" { action "pick_photo" format "primary_button" }
            }
            label { bind "message" format "message" }
            footer {
                format "footer"
                sides {
                    label "FILES YOU CHOOSE ONLY" { format "safe" }
                    label "V0.1.0  ·  IN-MEMORY RECENTS" { format "footer_hint" }
                }
            }
        }
    }
}
