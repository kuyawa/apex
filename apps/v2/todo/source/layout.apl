# AppLayout for ToDo v2 — default-first theme.
# No `page` format: themed host defaults already draw the semantic background.
scene {
    screen {
        header {
            sides {
                nowrap "true"
                label "APEX  /  TASKS" {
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
            label "ToDo" {
                format "title"
            }
            label "A clear list for a clear mind." {
            }
        }

        row {
            fill "true"
            textfield {
                bind "draft"
                placeholder "What needs doing?"
                submit "add"
                fill "true"
            }
            button "Add task" {
                action "add"
                format "primary_button"
            }
        }

        table {
            bind "todos"
            checked "done"
            badge "priorities"
            select "selected"
            toggle "toggle"
            cycle "cycle_priority"
            delete "delete"
            onselect "select"
            empty "Nothing on your list yet."
        }

        footer {
            format "footer"
            sides {
                row {
                    label {
                        bind "remaining"
                        format "title"
                    }
                    label "REMAINING" {
                        format "caption"
                    }
                    label "CURRENT TASK" {
                        format "caption"
                    }
                    label {
                        bind "selection_message"
                    }
                }
                row {
                    button "Clear completed" {
                        action "clear_completed"
                        format "button"
                    }
                    button "Delete selected" {
                        action "delete"
                        format "danger_button"
                    }
                }
            }
        }
    }
}
