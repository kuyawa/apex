# AppLayout for Expenses: list scene and add/edit form scene.
scene {
    format "page"

    scene "expense-list" {
        when "showing_list"
        screen {
            header {
                sides {
                    nowrap "true"
                    label "APEX  /  UTILITY 04" {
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
                label "Expenses" {
                    format "title"
                }
                label "Expense records in an app-private SQLite database." {
                    format "subtitle"
                }
                label {
                    bind "storage_status"
                    format "warning"
                }
                label {
                    bind "list_summary"
                    format "meta"
                }
            }

            datatable {
                headers "Date|Category|Note|Amount"
                bindings "dates|categories|notes|amount_texts"
                align "left|left|left|right"
                select "selected"
                onselect "row_selected"
                action "begin_edit"
                empty "No expenses yet. Use Add expense in the footer."
                format "ledger_table"
            }

            footer {
                format "footer"
                label {
                    bind "message"
                    format "message"
                }
                row {
                    button "Add expense" {
                        action "begin_add"
                        enabled "storage_ready"
                        format "primary_button"
                    }
                    button "Edit selected" {
                        action "begin_edit"
                        enabled "has_selection"
                        format "secondary_button"
                    }
                    button "Delete selected" {
                        action "delete_selected"
                        enabled "has_selection"
                        format "quiet_button"
                    }
                }
                sides {
                    label "SQLITE · APP STORAGE" {
                        format "safe"
                    }
                    label "V0.1.0  ·  SQLITE  ·  APP STORAGE" {
                        format "footer_hint"
                    }
                }
            }
        }
    }

    scene "expense-form" {
        when "showing_form"
        screen {
            header {
                sides {
                    nowrap "true"
                    label "APEX  /  UTILITY 04  /  FORM" {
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
                label {
                    bind "form_title"
                    format "title"
                }
                label "Saving returns to the list." {
                    format "subtitle"
                }
            }

            label "AMOUNT" {
                format "field_label"
            }
            textfield {
                bind "draft_amount"
                placeholder "e.g. 12.50"
                submit "save_expense"
                fill "true"
                format "input"
            }
            label "DATE" {
                format "field_label"
            }
            textfield {
                bind "draft_date"
                placeholder "YYYY-MM-DD"
                submit "save_expense"
                fill "true"
                format "input"
            }
            label "CATEGORY" {
                format "field_label"
            }
            textfield {
                bind "draft_category"
                placeholder "e.g. Food"
                submit "save_expense"
                fill "true"
                format "input"
            }
            label "NOTE" {
                format "field_label"
            }
            textfield {
                bind "draft_note"
                placeholder "optional"
                submit "save_expense"
                fill "true"
                format "input"
            }

            row {
                button "Save expense" {
                    action "save_expense"
                    format "primary_button"
                }
                button "Cancel" {
                    action "back"
                    format "quiet_button"
                }
            }
            label "Amount in dollars; Date must be a real YYYY-MM-DD date; Category is required." {
                format "caption"
            }
            label {
                bind "message"
                format "message"
            }

            footer {
                format "footer"
                sides {
                    label "SQLITE · APP STORAGE" {
                        format "safe"
                    }
                    label "V0.1.0  ·  SQLITE  ·  APP STORAGE" {
                        format "footer_hint"
                    }
                }
            }
        }
    }
}
