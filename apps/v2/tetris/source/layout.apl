# One generic Canvas; Tetris lives entirely in script.aps.
scene {
    format "page"
    canvas "Tetris" {
        bind "frame"
        action "canvas_event"
        tick "ticking"
        back_when "help_on"
    }
}
