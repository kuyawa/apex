# Gallery: thumbnail list on the first scene, full-width preview on the second.
scene {
    format "page"

    scene "gallery" {
        when "showing_gallery"
        screen {
            header {
                sides {
                    nowrap "true"
                    label "Gallery" { format "title" }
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
                        button "Add photo…" { action "pick_photo" format "primary_button" }
                    }
                }
                label { bind "message" format "message" }
            }
            thumbnails {
                bindings "photo_paths"
                select "selected"
                onselect "select_photo"
                empty "No photos are available."
                format "thumbs"
            }
            footer {
                format "footer"
                sides {
                    label "READ-ONLY PHOTOS" { format "safe" }
                    label "SELECT A THUMBNAIL TO PREVIEW" { format "footer_hint" }
                }
            }
        }
    }

    scene "preview" {
        when "showing_preview"
        screen {
            header {
                sides {
                    nowrap "true"
                    label "APEX  /  GALLERY  /  PREVIEW" { format "eyebrow" }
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
                    label "PHOTOS ARE READ-ONLY IN THE PREVIEW" { format "safe" }
                    label "READ-ONLY  ·  ZOOM + PAN" { format "footer_hint" }
                }
            }
        }
    }
}
