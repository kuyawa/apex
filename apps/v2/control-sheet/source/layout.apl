# AppLayout for Control Sheet v2 — the first design-system consumer.
# `center` stays absent until its desktop and Android semantics match.
scene {
    format "page"

    screen {
        header {
            sides {
                nowrap "true"
                label "APEX  /  CONTROL SHEET  /  02" {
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
            label "Control Sheet" {
                format "title"
            }
            label "One semantic system, shown live: light and dark, pointer and keyboard." {
                format "subtitle"
            }
        }

        label "DATA TABLE" {
            format "section"
        }
        label "A real four-column dataset: text, selection, hover, keyboard focus, and two disabled Next rows." {
            format "body"
        }
        datatable {
            headers "Workstream|Platform|Owner|Status"
            bindings "data_workstreams|data_platforms|data_owners|data_statuses"
            select "data_selected"
            onselect "select_data"
            action "select_data"
            disabled "data_disabled"
            empty "No rows yet. Select another dataset to start over."
            format "datatable"
        }
        sides {
            label {
                bind "data_notice"
                format "value"
            }
            label "UP / DOWN MOVE  ·  ENTER SELECTS  ·  TAB FOCUSES" {
                format "caption"
            }
        }
        row {
            label "PLATFORM" {
                format "caption"
            }
            label {
                bind "data_platform_notice"
                format "value"
            }
            label "OWNER" {
                format "caption"
            }
            label {
                bind "data_owner_notice"
                format "value"
            }
            label "STATUS" {
                format "caption"
            }
            label {
                bind "data_status_notice"
                format "value"
            }
        }

        label "BUTTONS & INTERACTION" {
            format "section"
        }
        label "Roles share one shape. The runtime supplies rest, hover, pressed, focus, and disabled colors." {
            format "body"
        }
        row {
            button "Count +1" {
                action "increment"
                format "primary_button"
            }
            button "Reset count" {
                action "reset_count"
                format "button"
            }
            button "Restore list" {
                action "restore_list"
                format "quiet_button"
            }
            button "Clear list" {
                action "clear_list"
                format "danger_button"
            }
            button "Invalid index" {
                action "bad_index"
                format "quiet_button"
            }
            button "Disabled" {
                action "disabled_probe"
                enabled "never"
                format "button"
            }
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
        label "Hover and press the buttons; Tab to any control for the focus ring. Disabled text stays readable." {
            format "caption"
        }

        label "TEXT FIELD" {
            format "section"
        }
        label "Submit text, then try an empty submit. Empty input shows the invalid field state." {
            format "body"
        }
        row {
            fill "true"
            textfield {
                bind "input"
                placeholder "Type here, then Enter or Submit"
                submit "submit_input"
                fill "true"
                invalid "input_invalid"
                format "input"
            }
            button "Submit" {
                action "submit_input"
                format "primary_button"
            }
        }
        label {
            bind "echo"
            format "accent_message"
        }
        textfield {
            bind "locked_text"
            enabled "never"
            placeholder "Disabled field"
            fill "true"
            format "input"
        }
        label "The disabled field keeps its text, border, and label readable." {
            format "caption"
        }
        label "SUCCESS  ·  Permissions are not required" {
            format "success_message"
        }
        label "WARNING  ·  This probe is read-only" {
            format "warning_message"
        }

        label "LIST" {
            format "section"
        }
        label "Six rows, clear and restore; Delta is a disabled row." {
            format "body"
        }
        list {
            bind "list_items"
            select "list_selected"
            disabled "list_disabled"
            format "list"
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

        label "CHECKLIST" {
            format "section"
        }
        label "Select a row or toggle a box. Script is disabled; arrows skip it." {
            format "body"
        }
        checklist {
            bind "check_items"
            checked "check_flags"
            select "check_selected"
            toggle "toggle_check"
            disabled "check_disabled"
            format "checklist"
        }

        label "TASK TABLE" {
            format "section"
        }
        label "The task table keeps its priority, done, and delete actions; Script passes is disabled." {
            format "body"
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
            disabled "table_disabled"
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

        stack {
            label "FORMAT + VALUE PROBES" {
                format "section"
            }
            label "These retain the original coverage checks while consuming the same theme." {
                format "body"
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
        }

        footer {
            format "footer"
            sides {
                label "NO PERMISSIONS REQUESTED" {
                    format "safe"
                }
                label "V0.2.0  ·  CONTROL SHEET  ·  V2" {
                    format "footer_hint"
                }
            }
        }
    }
}
