pub struct Entry {
    pub years: &'static str,
    pub title: &'static str,
    pub place: &'static str,
    pub note: &'static str,
}

pub struct Paper {
    pub title: &'static str,
    pub venue: &'static str,
    pub url: &'static str,
}

pub const AUTHOR_NAME: &str = "Daniel Boros";
pub const PORTRAIT_PATH: &str = "/daniel-boros.jpg";
/// `None` hides the CV button.
pub const CV_PATH: Option<&str> = Some("/cv.pdf");

pub const MAINTAINED: &[&str] = &[
    "stochastic-rs",
    "tako",
    "rsql",
    "candding",
    "iTransformer",
    "react-native-qdrant-edge",
    "async-safe-defer",
    "react-native-scc",
    "ito",
];

pub const EXPERIENCE: &[Entry] = &[
    Entry {
        years: "2025..",
        title: "Senior Rust Engineer",
        place: "Qdrant",
        note: "Core engineer on scalable cloud inference and the core product.",
    },
    Entry {
        years: "2025..",
        title: "Core Rust Engineer, part-time",
        place: "AlgoFusion",
        note: "Quant lead; designs and builds the trading engine.",
    },
    Entry {
        years: "2024..",
        title: "Co-owner",
        place: "Rust-DD",
        note: "Founded and runs the Rust-DD open-source community and this blog with Daniel Zelei.",
    },
    Entry {
        years: "2022..2025",
        title: "Senior Software Engineer",
        place: "Kadasolutions",
        note: "Backend, AI and data processing in Rust: Tokio, Axum, Candle, ONNX, Rayon and GeoRust.",
    },
    Entry {
        years: "2021..2025",
        title: "Researcher",
        place: "AI Research Group, Eötvös Loránd University",
        note: "Deep learning and parameter estimation of fractional processes; maintaining stochastic-rs.",
    },
    Entry {
        years: "2018..",
        title: "Chief Technology Officer",
        place: "GymPiper",
        note: "Leads mobile and web development on Rust, TypeScript and Google Cloud.",
    },
    Entry {
        years: "2012..2018",
        title: "Principal CFO",
        place: "GetPro",
        note: "Finance and accounting; taught advanced mathematics and mechanics to engineering students.",
    },
];

pub const EDUCATION: &[Entry] = &[
    Entry {
        years: "2022..",
        title: "PhD, Computational and Applied Mathematics",
        place: "Eötvös Loránd University",
        note: "",
    },
    Entry {
        years: "2019..2022",
        title: "MSc, Actuarial and Financial Mathematics",
        place: "Corvinus University of Budapest",
        note: "",
    },
    Entry {
        years: "2009..2017",
        title: "BSc, Civil Engineering",
        place: "Budapest University of Technology and Economics",
        note: "",
    },
];

pub const PAPERS: &[Paper] = &[
    Paper {
        title: "A Fractional Process with Jumps for Modeling Karstic Spring Discharge Data",
        venue: "Mathematics 13(18), 2025",
        url: "https://www.mdpi.com/2227-7390/13/18/2928",
    },
    Paper {
        title: "Deep learning the Hurst parameter of linear fractional processes and assessing its reliability",
        venue: "Quality and Reliability Engineering International, 2024",
        url: "https://doi.org/10.1002/qre.3641",
    },
    Paper {
        title: "Parameter Estimation of Long Memory Stochastic Processes with Deep Neural Networks",
        venue: "arXiv:2410.03776, 2024, with Bálint Csanády et al.",
        url: "https://arxiv.org/abs/2410.03776",
    },
];

pub const AWARD: &str = "Best Presentation Award at ICMFE 2023 in New York, for “Fast Estimation of Fractional Process Parameters in Rough Financial Models Using Artificial Intelligence”.";

pub const TOOLBOX: &[(&str, &str)] = &[
    ("Languages", "Rust, TypeScript, Python, R"),
    ("Backend", "Tokio, Axum, Actix, Tower, Hono"),
    ("Frontend", "React, React Native, Dioxus, Leptos, Tauri"),
    ("AI and ML", "Candle, Mistral.rs, tch-rs, OpenCV, TensorFlow, Keras"),
    ("Data", "Polars, Rayon, ndarray, GeoRust, pandas, scikit-learn"),
    ("Infrastructure", "Google Cloud, Docker, PostgreSQL, GraphQL"),
    ("Spoken", "Hungarian, English, German"),
];

pub const TRAITS: &[&str] = &[
    "Maintainer",
    "Author",
    "Researcher",
    "Experience",
    "Education",
    "Toolbox",
];

#[cfg(test)]
mod tests {
    use super::{CV_PATH, MAINTAINED, PORTRAIT_PATH};
    use crate::repos;

    #[test]
    fn maintained_crates_are_listed_as_open_source() {
        let missing = MAINTAINED
            .iter()
            .copied()
            .filter(|name| repos::find(name).is_none())
            .collect::<Vec<_>>();

        assert!(missing.is_empty(), "missing from the open source list: {missing:?}");
    }

    #[test]
    fn linked_files_are_published() {
        let published = |path: &str| {
            std::path::Path::new("public")
                .join(path.trim_start_matches('/'))
                .exists()
        };

        assert!(published(PORTRAIT_PATH));
        assert!(CV_PATH.is_none_or(published));
    }
}
