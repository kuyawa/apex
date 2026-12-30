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
                label "Feed Reader" {
                    format "title"
                }
                label "Three fixed sources. Refresh the selected feed, then pick a headline to read." {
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
                button "Engadget" {
                    action "select_engadget"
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
            sides {
                label {
                    bind "status"
                    format "message"
                }
                button "Refresh" {
                    action "refresh"
                    format "primary_button"
                }
            }

            datatable {
                headers "DATE|HEADLINE"
                bindings "dates|titles"
                select "selected_article"
                onselect "select_article"
                action "select_article"
                empty "No articles loaded. Press Refresh to fetch the selected feed."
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
            header {
                label "APEX  /  FEED READER  /  READER" {
                    format "eyebrow"
                }
                label {
                    bind "detail_title"
                    format "article_title"
                }
                label {
                    bind "detail_meta"
                    format "subtitle"
                }
            }

            row {
                button "← Back" {
                    action "back"
                    format "quiet_button"
                }
                button "Open article" {
                    action "open_article"
                    format "primary_button"
                }
            }

            label "SUMMARY FROM THE FEED" {
                format "section"
            }
            label {
                bind "detail_summary"
                format "body"
            }
            label "ORIGINAL ARTICLE" {
                format "section"
            }
            label {
                bind "detail_link"
                format "link"
            }

            footer {
                format "footer"
                sides {
                    label "READER  ·  BACK RETURNS TO HEADLINES" {
                        format "footer_hint"
                    }
                    label "SUMMARIES COME FROM THE FEED" {
                        format "footer_hint"
                    }
                }
            }
        }
    }
}
