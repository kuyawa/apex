# QR Scanner: live camera scan → result → safe browser opening.
scene {
    format "page"

    scene "scanner" {
        when "showing_scanner"
        screen {
            header {
                sides {
                    nowrap "true"
                    label "APEX  /  QR SCANNER  /  0.1.0" {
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
                label "QR Scanner" {
                    format "title"
                }
                label { bind "message" format "subtitle" }
            }
            camera {
                facing "back"
                mode "qr"
                bind "qr_text"
                action "qr_found"
                format "viewfinder"
            }
            row {
                button "Choose QR image…" {
                    action "pick_qr_image"
                    format "quiet_button"
                }
                button "Try sample QR" {
                    action "scan_sample"
                    format "quiet_button"
                }
                label "Decoded on device. Nothing is uploaded." {
                    format "caption"
                }
            }
            footer {
                label "CAMERA ONLY  ·  ON-DEVICE DECODE  ·  NOTHING UPLOADED" { format "caption" }
            }
        }
    }

    scene "result" {
        when "showing_result"
        screen {
            header {
                sides {
                    nowrap "true"
                    label "APEX  /  QR SCANNER  /  RESULT" {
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
                label "QR code found" {
                    format "title"
                }
                label { bind "message" format "subtitle" }
            }
            label { bind "qr_text" format "result_text" }
            label "Only http(s) links open in the browser. Other content stays text." {
                format "caption"
            }
            row {
                button "Open in browser" {
                    action "open_result"
                    format "primary_button"
                }
                button "Scan again" {
                    action "scan_again"
                    format "quiet_button"
                }
            }
            footer {
                label "RESULT  ·  NOTHING OPENS WITHOUT YOUR CLICK" { format "caption" }
            }
        }
    }
}
