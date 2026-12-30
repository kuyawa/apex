# Feed Reader — three fixed sources, a headline list, and an article reader.
scene {
    format "page"

    scene "headlines" {
        when "showing_list"
        screen {
            header {
                label "APEX  /  FEED READER  /  0.2.0" {
                    format "eyebrow"
                }
                sides {
                    nowrap "true"
                    label "Feed Reader" {
                        format "title"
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
                label "Three fixed sources. Choose a source to load its headlines, then pick one to read." {
                    format "subtitle"
                }
            }

            label "SOURCES" {
                format "section"
            }
            row {
                fill "true"
                button "Hacker News" {
                    action "select_hn"
                    fill "true"
                    format "feed_button"
                }
                button "Ars Technica" {
                    action "select_ars"
                    fill "true"
                    format "feed_button"
                }
                button "The Verge" {
                    action "select_verge"
                    fill "true"
                    format "feed_button"
                }
            }

            label "CURRENT FEED" {
                format "section"
            }
            label {
                bind "source_name"
                format "source"
            }
            label {
                bind "status"
                format "message"
            }

            datatable {
                headers "HEADLINE"
                bindings "titles"
                select "selected_article"
                onselect "select_article"
                action "select_article"
                empty "No articles loaded. Choose a source above to try again."
                format "articles"
            }

            footer {
                format "footer"
                sides {
                    label "ONLY THE THREE SOURCES ABOVE" {
                        format "footer_hint"
                    }
                    label "SELECT A HEADLINE TO READ" {
                        format "footer_hint"
                    }
                }
            }
        }
    }

    scene "reader" {
        when "showing_reader"
        screen {
            fill "true"
            header {
                sides {
                    nowrap "true"
                    button "← Back" {
                        action "back"
                        format "quiet_button"
                    }
                    button "Open in browser" {
                        action "open_article"
                        format "button"
                    }
                }
            }
            webview {
                bind "detail_link"
                fill "true"
            }
        }
    }
}
