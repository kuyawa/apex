# Gallery: bundled thumbnails, selected preview, and an add-photo picker.
scene {
    format "page"

    scene "gallery" {
        screen {
            header {
                label "APEX  /  GALLERY" { format "eyebrow" }
                label "Gallery" { format "title" }
                label "Bundled sample images, plus photos you choose. Select a thumbnail to preview it." { format "subtitle" }
            }
            label "BUNDLED SAMPLES + FILES YOU CHOOSE · READ-ONLY FILE ACCESS" { format "warning" }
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
            label "PREVIEW" { format "section" }
            image { bind "image_path" format "photo" }
            label "Wheel or pinch to zoom · + / − / Fit buttons · scrollbars pan when zoomed." { format "caption" }
            label { bind "image_meta" format "summary" }
            footer {
                format "footer"
                sides {
                    label "SAMPLES ARE BUNDLED; ADDED FILES ARE READ-ONLY" { format "safe" }
                    label "V0.1.0  ·  THUMBNAILS + PREVIEW" { format "footer_hint" }
                }
            }
        }
    }
}
