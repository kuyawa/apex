# Selfie Booth: front-camera viewfinder → review → session gallery.
scene {
    format "page"

    scene "camera" {
        when "showing_camera"
        screen {
            header {
                sides {
                    nowrap "true"
                    label "APEX  /  SELFIE BOOTH  /  0.1.0" {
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
                label "Selfie Booth" {
                    format "title"
                }
                label { bind "message" format "subtitle" }
            }
            camera {
                facing "front"
                mode "photo"
                bind "shot"
                action "photo_ready"
                format "viewfinder"
            }
            row {
                button "Take photo" {
                    action "take_photo"
                    enabled "can_capture"
                    format "primary_button"
                }
                button "Clear gallery" {
                    action "clear_gallery"
                    format "quiet_button"
                }
            }
            label "SAVED SELFIES" {
                format "section"
            }
            thumbnails {
                bindings "photos"
                select "photo_selected"
                onselect "select_photo"
                empty "No saved selfies yet. Take one above."
                format "thumbs"
            }
            footer {
                label "CAMERA ONLY  ·  FRONT CAMERA  ·  SESSION GALLERY" { format "caption" }
            }
        }
    }

    scene "review" {
        when "showing_review"
        screen {
            header {
                sides {
                    nowrap "true"
                    label "APEX  /  SELFIE BOOTH  /  REVIEW" {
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
                label "Keep this selfie?" {
                    format "title"
                }
                label { bind "message" format "subtitle" }
                row {
                    button "Save to gallery" {
                        action "save_shot"
                        format "primary_button"
                    }
                    button "Retake" {
                        action "retake"
                        format "quiet_button"
                    }
                }
            }
            image {
                bind "shot"
                format "photo"
            }
            footer {
                label "REVIEW  ·  NOTHING SAVED UNTIL YOU CHOOSE" { format "caption" }
            }
        }
    }
}
