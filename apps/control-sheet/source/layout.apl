# AppLayout for Control Sheet: a portable coverage probe.
# `center` is intentionally absent; its desktop and Android semantics differ.
scene {
    format "page"

    screen {
        header {
            label "APEX  /  SHOWCASE 01" {
                format "eyebrow"
            }
            label "Control Sheet" {
                format "title"
            }
            label "A live coverage probe for layout, format, state, and action." {
                format "subtitle"
            }
        }

        stack {
            label "FORMAT + VALUE PROBES" {
                format "section"
            }
            label "This deliberately long line checks wrapping on a narrow phone and on a wide desktop without losing the end of the sentence." {
                format "body"
            }
        }

        row {
            label "DEFAULT" {
            }
            label "COLOR ONLY" {
                format "color_only"
            }
            label "SIZE ONLY" {
                format "size_only"
            }
        }

        row {
            label {
                bind "big_number"
                format "number"
            }
            label "BIG INTEGER" {
                format "caption"
            }
            label {
                bind "active"
                format "value"
            }
            label "BOOL STATE" {
                format "caption"
            }
        }

        row {
            fill "true"
            textfield {
                bind "input"
                placeholder "Type here, then Enter or Submit"
                submit "submit_input"
                fill "true"
                format "input"
            }
            button "Submit" {
                action "submit_input"
                format "primary_button"
            }
        }

        label {
            bind "echo"
            format "echo"
        }

        row {
            label "BUTTON PRESSES" {
                format "caption"
            }
            label {
                bind "presses"
                format "value"
            }
            label "SUBMISSIONS" {
                format "caption"
            }
            label {
                bind "submissions"
                format "value"
            }
        }

        row {
            button "Count +1" {
                action "increment"
                format "button"
            }
            button "Reset count" {
                action "reset_count"
                format "button"
            }
            button "Clear list" {
                action "clear_list"
                format "quiet_button"
            }
            button "Restore list" {
                action "restore_list"
                format "quiet_button"
            }
            button "Invalid index" {
                action "bad_index"
                format "danger_button"
            }
        }

        label "LIST — six rows, scroll inside it, then select one" {
            format "section"
        }
        list {
            bind "list_items"
            select "list_selected"
            format "list"
        }

        label "CHECKLIST — select a row or toggle a box" {
            format "section"
        }
        checklist {
            bind "check_items"
            checked "check_flags"
            select "check_selected"
            toggle "toggle_check"
            format "checklist"
        }

        row {
            label "LIST INDEX" {
                format "caption"
            }
            label {
                bind "list_selected"
                format "value"
            }
            label "CHECKED" {
                format "caption"
            }
            label {
                bind "check_count"
                format "value"
            }
            label "CHECKLIST INDEX" {
                format "caption"
            }
            label {
                bind "check_selected"
                format "value"
            }
        }

        label "TABLE — select a title, cycle a badge, toggle, or delete" {
            format "section"
        }
        table {
            bind "table_items"
            checked "table_done"
            badge "table_badges"
            select "table_selected"
            toggle "toggle_table"
            cycle "cycle_table"
            delete "delete_table"
            onselect "select_table"
            empty "No table rows — reload to start over."
            format "table"
        }

        row {
            label "TABLE SELECTION" {
                format "caption"
            }
            label {
                bind "table_notice"
                format "value"
            }
        }

        row {
            button "Delete selected" {
                action "delete_table"
                format "danger_button"
            }
            button "Trigger invalid index (rolled back)" {
                action "bad_index"
                format "quiet_button"
            }
        }

        label {
            bind "guard"
            format "caption"
        }

        footer {
            format "footer"
            sides {
                label "NO PERMISSIONS REQUESTED" {
                    format "safe"
                }
                label "V0.1.0  ·  RELOAD TO RESET" {
                    format "footer_hint"
                }
            }
        }
    }
}
