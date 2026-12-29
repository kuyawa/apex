# AppLayout prototype 5: the full-window ToDo workspace.
scene {
    format "page"

    screen {
        header {
            label "APEX  /  TASKS" {
                format "eyebrow"
            }
            label "ToDo" {
                format "title"
            }
            label "A clear list for a clear mind." {
                format "subtitle"
            }
        }

        row {
            fill "true"
            textfield {
                bind "draft"
                placeholder "What needs doing?"
                submit "add"
                fill "true"
                format "input"
            }
            button "Add task" {
                action "add"
                format "add"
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
            format "table"
        }

        footer {
            format "footer"
            sides {
                row {
                    label {
                        bind "remaining"
                        format "count"
                    }
                    label "REMAINING" {
                        format "footer_label"
                    }
                    label "CURRENT TASK" {
                        format "footer_label"
                    }
                    label {
                        bind "selection_message"
                        format "selection"
                    }
                }
                row {
                    button "Clear completed" {
                        action "clear_completed"
                        format "clear"
                    }
                    button "Delete selected" {
                        action "delete"
                        format "danger"
                    }
                }
            }
        }
    }
}
