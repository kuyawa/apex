# AppLayout prototype 2 for the ToDo app.
scene {
    format "page"

    center {
        stack {
            label "ToDo" {
                format "heading"
            }

            label "Type a task. Enter adds it." {
                format "hint"
            }

            row {
                textfield {
                    bind "draft"
                    placeholder "What needs doing?"
                    submit "add"
                    format "input"
                }
                button "Add" {
                    action "add"
                    format "button"
                }
            }

            list {
                bind "todos"
                select "selected"
                format "list"
            }

            button "Delete selected" {
                action "delete"
                format "button"
            }
        }
    }
}
