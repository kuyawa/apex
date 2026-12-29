# Gallery: thumbnail list on the first scene, full-width preview on the second.
scene {
    format "page"

    scene "gallery" {
        when "showing_gallery"
        screen {
            header {
                label "APEX  /  GALLERY" { format "eyebrow" }
                label "Gallery" { format "title" }
                label "Choose a thumbnail to open its full-width preview." { format "subtitle" }
            }
            label "PHOTOS" { format "section" }
            thumbnails {
                bindings "photo_paths"
                select "selected"
                onselect "select_photo"
                empty "No photos are available."
                format "thumbs"
            }
            row {
                button "Add photo…" { action "pick_photo" format "primary_button" }
            }
            label { bind "message" format "message" }
            footer {
                format "footer"
                sides {
                    label "SAMPLES ARE BUNDLED; ADDED FILES ARE READ-ONLY" { format "safe" }
                    label "SELECT A PHOTO TO PREVIEW" { format "footer_hint" }
                }
            }
        }
    }

    scene "preview" {
        when "showing_preview"
        screen {
            header {
                label "APEX  /  GALLERY  /  PREVIEW" { format "eyebrow" }
                label { bind "image_label" format "title" }
                label { bind "image_meta" format "summary" }
                row {
                    button "← Back to gallery" { action "back" format "quiet_button" }
                }
            }
            image { bind "image_path" fill "true" format "photo" }
            label "Wheel or pinch to zoom · + / − / Fit buttons · scrollbars pan when zoomed." { format "caption" }
            footer {
                format "footer"
                sides {
                    label "SAMPLES ARE BUNDLED; ADDED FILES ARE READ-ONLY" { format "safe" }
                    label "READ-ONLY  ·  ZOOM + PAN" { format "footer_hint" }
                }
            }
        }
    }
}
