# Theme Lab: the APEX design-system state matrix on both hosts.
scene {
    format "page"

    screen {
        header {
            sides {
                nowrap "true"
                label "APEX  /  THEME LAB  /  0.2.0" {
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
            label "Theme Lab" {
                format "title"
            }
            label "Every control role and state in one live page. Switch theme or High contrast with the buttons above." {
                format "subtitle"
            }
        }

        label "BUTTON ROLES" {
            format "section"
        }
        row {
            button "Primary" {
                action "increment"
                format "primary_button"
            }
            button "Secondary" {
                action "increment"
                format "button"
            }
            button "Quiet" {
                action "increment"
                format "quiet_button"
            }
            button "Destructive" {
                action "increment"
                format "danger_button"
            }
            button "Disabled" {
                action "increment"
                enabled "never"
                format "button"
            }
        }
        label "Each role has rest, hover, pressed, focus, and disabled token recipes." {
            format "caption"
        }

        label "TEXT FIELDS" {
            format "section"
        }
        row {
            fill "true"
            textfield {
                bind "input"
                placeholder "Type here, then Submit for the invalid state"
                submit "submit_input"
                fill "true"
                invalid "input_invalid"
                helper "input_helper"
                warning "input_warning"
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
        label "SUCCESS  ·  Completion is confirmed" {
            format "success_message"
        }
        label "WARNING  ·  This is a read-only surface" {
            format "warning_message"
        }
        label "ERROR  ·  The field above is invalid" {
            format "danger_message"
        }

        label "LIST + CHECKLIST" {
            format "section"
        }
        list {
            bind "list_items"
            select "list_selected"
            disabled "list_disabled"
            format "list"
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
            empty "No table rows yet."
            format "table"
        }

        label "DATA TABLE" {
            format "section"
        }
        datatable {
            headers "Workstream|Platform|Owner|Status"
            bindings "data_workstreams|data_platforms|data_owners|data_statuses"
            select "data_selected"
            onselect "select_data"
            action "select_data"
            disabled "data_disabled"
            empty "No rows yet."
            format "datatable"
        }
        label {
            bind "data_notice"
            format "accent_message"
        }

        label "THUMBNAILS + IMAGE PREVIEW" {
            format "section"
        }
        thumbnails {
            bindings "photo_paths"
            select "photo_selected"
            onselect "select_photo"
            disabled "photo_disabled"
            empty "No photos are available."
        }
        image {
            bind "photo_path"
        }
        label "One thumbnail is disabled. Select an enabled tile to change the preview." {
            format "caption"
        }

        footer {
            format "footer"
            sides {
                label "NO PERMISSIONS REQUESTED" {
                    format "safe"
                }
                label "V0.2.0  ·  THEME LAB  ·  STATE MATRIX" {
                    format "footer_hint"
                }
            }
        }
    }
}
