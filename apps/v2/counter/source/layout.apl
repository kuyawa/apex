# AppLayout prototype 1 for the Counter app.
scene {
    format "page"

    center {
        stack {
            label "Counter" {
                format "caption"
            }

            label {
                bind "count"
                format "number"
            }

            row {
                button "−1" {
                    action "decrement"
                    format "button"
                }
                button "Reset" {
                    action "reset"
                    format "button"
                }
                button "+1" {
                    action "increment"
                    format "button"
                }
            }
        }
    }
}
