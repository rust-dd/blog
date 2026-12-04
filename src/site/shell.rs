use topcoat::{
    Result,
    context::Cx,
    runtime::{Event, Signal, signal},
    view::{Child, View, component, view},
};

/// Target of the skip link.
pub const CONTENT_ID: &str = "content";
pub const SEARCH_PLACEHOLDER: &str = "Search posts and modules";

/// `/?q=…`, the home page filtered by a search or module name.
pub fn home_query(query: &str) -> String {
    let mut href = String::from("/?q=");
    for byte in query.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => href.push(byte as char),
            b' ' => href.push('+'),
            _ => href.push_str(&format!("%{byte:02X}")),
        }
    }
    href
}

#[component]
pub async fn sidebar(cx: &Cx, #[default] meta: Option<String>, #[default] child: Child<'_>) -> Result<impl View> {
    let meta = meta.unwrap_or_else(|| "Rust engineering notes".to_owned());
    let open = signal(cx, || false);

    Ok(view! {
        <aside class="shell-side">
            // A checkbox, so the phone menu also opens without the runtime.
            <input
                type="checkbox"
                id="side-toggle"
                class="side-toggle-input"
                aria-controls="side-nav"
                :checked=$(open.get())
                @change=$(|e: Event| open.set(e.target.checked))
            >
            <div class="side-head">
                <a href="/" class="crate-mark">
                    <span class="crate-logo" aria-hidden="true">"dd"</span>
                    <span class="crate-text">
                        <span class="crate-name">"rust_dd"</span>
                        <span class="crate-meta">(meta)</span>
                    </span>
                </a>
                <label for="side-toggle" class="side-toggle">
                    <span class="side-toggle-closed">"Menu"</span>
                    <span class="side-toggle-open">"Close"</span>
                </label>
            </div>
            <nav
                id="side-nav"
                aria-label="Site"
                class="side-nav"
                @click=$(|_e: Event| open.set(false))
            >
                (child)
                side_group(
                    title: "More",
                    <li>
                        <a href="/about" class="side-link side-code text-mod">
                            "about"
                        </a>
                    </li>
                    <li>
                        <a href="/projects" class="side-link side-code text-mod">
                            "projects"
                        </a>
                    </li>
                    <li>
                        <a href="/opensource" class="side-link side-code text-mod">
                            "open_source"
                        </a>
                    </li>
                    <li>
                        <a href="/rss.xml" class="side-link side-code text-mod">
                            "rss"
                        </a>
                    </li>
                )
            </nav>
        </aside>
    })
}

#[component]
pub async fn side_group(cx: &Cx, #[into] title: String, #[default] child: Child<'_>) -> Result<impl View> {
    Ok(view! {
        <section class="side-group">
            <h2 class="side-title">(title)</h2>
            <ul class="side-list">(child)</ul>
        </section>
    })
}

/// A plain GET form, so searching from any page lands on the filtered home page.
#[component]
pub async fn search_bar(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <div class="shell-search">
            <form class="search" role="search" action="/" method="get">
                <label for="search" class="sr-only">(SEARCH_PLACEHOLDER)</label>
                <input
                    id="search"
                    name="q"
                    type="search"
                    class="search-input"
                    placeholder=(SEARCH_PLACEHOLDER)
                    autocomplete="off"
                    spellcheck="false"
                >
                <kbd class="search-key" aria-hidden="true">"S"</kbd>
            </form>
        </div>
    })
}

/// The home page's search field, filtering the post list as you type.
#[component]
pub async fn live_search_bar(cx: &Cx, query: &Signal<String>) -> Result<impl View> {
    Ok(view! {
        <div class="shell-search">
            <form class="search" role="search" action="/" method="get">
                <label for="search" class="sr-only">(SEARCH_PLACEHOLDER)</label>
                <input
                    id="search"
                    name="q"
                    type="search"
                    class="search-input"
                    placeholder=(SEARCH_PLACEHOLDER)
                    autocomplete="off"
                    spellcheck="false"
                    :value=$(query.get())
                    @input=$(|e: Event| query.set(e.target.value))
                    @keydown=$(|e: Event| {
                        if e.key == "Escape" {
                            query.set("".to_owned())
                        }
                    })
                >
                <kbd class="search-key" aria-hidden="true">"S"</kbd>
            </form>
        </div>
    })
}

#[component]
pub async fn footer(cx: &Cx) -> Result<impl View> {
    Ok(view! {
        <footer class="shell-footer">
            <p>"Rust-DD is Daniel Boros and Daniel Zelei."</p>
            <nav aria-label="Elsewhere" class="footer-links">
                <a href="/rss.xml">"RSS"</a>
                <a
                    href="https://github.com/rust-dd"
                    rel="noopener noreferrer"
                    target="_blank"
                >
                    "GitHub"
                </a>
                <a
                    href="https://www.linkedin.com/company/rust-dd"
                    rel="noopener noreferrer"
                    target="_blank"
                >
                    "LinkedIn"
                </a>
                <a
                    href="https://x.com/rust_dd"
                    rel="noopener noreferrer"
                    target="_blank"
                >
                    "X"
                </a>
                <a href="mailto:info@rust-dd.com">"info@rust-dd.com"</a>
            </nav>
        </footer>
    })
}

#[component]
pub async fn section_heading(cx: &Cx, id: &str, title: &str) -> Result<impl View> {
    Ok(view! {
        <h2 id=(id) class="doc-h2">
            <a
                class="doc-anchor"
                href=(format!("#{id}"))
                aria-label=(format!("Link to {title}"))
            >
                "§"
            </a>
            (title)
        </h2>
    })
}

#[cfg(test)]
mod tests {
    use super::home_query;

    #[test]
    fn home_query_percent_encodes_the_search() {
        assert_eq!(home_query("low_level"), "/?q=low_level");
        assert_eq!(home_query("rust & 100%"), "/?q=rust+%26+100%25");
        assert_eq!(home_query("Eötvös"), "/?q=E%C3%B6tv%C3%B6s");
    }
}
