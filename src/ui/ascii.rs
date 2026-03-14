//! ASCII art and decorative elements for terminal display

/// ASCII art logos and banners
pub mod logos {
    /// Starlight CLI logo
    pub const STARLIGHT_LOGO: &str = r#"
    ____  __    ____  ____   _____  ______
   |  _ \/ /   |  _ \|  _  \ / ____||  ____|
   | |_) /| | | |_) | |_) || (___ |  ____)
   |  _ < | |  _  <|  _  < \___ \| |  __  |
   | |_) || | |_) || |_) || ____) | | |____
   |____/ |____/|____/|_____||______|______|
"#;

    /// Simple starlight logo
    pub const STARLIGHT_SIMPLE: &str = r#"
     ★⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆
    ⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆
     ⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆
    ⋆⋆⋆  STARLIGHT  ⋆⋆⋆⋆
    ⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆
     ⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆
    ⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆
     ★⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆⋆
"#;

    /// Rust logo
    pub const RUST_LOGO: &str = r#"
       ______   ______
      /      \ /      \
     /        \        \
    /          \          \
   |    ____    \    ____|
   |   |    |    |   |    |
   |   |____|    |   |____|
    |          |   |          |
    \_________/   \________/
"#;

    /// Welcome banner
    pub const WELCOME: &str = r#"
     ╔════════════════════════════════════════════════════════╗
     ║                                                      ║
     ║   🚀  STARLIGHT CLI - TERMINAL AI ASSISTANT      ║
     ║                                                      ║
     ║   Version 3.2.0 • Production Ready               ║
     ║   30+ Commands • RAG • Multimodal               ║
     ║                                                      ║
     ╚══════════════════════════════════════════════════════╝
"#;
}

/// Loading animations
pub mod animations {
    /// Classic spinner frames
    pub const CLASSIC_SPINNER: &[&str] &["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

    /// Dots animation frames
    pub const DOTS: &[&str] &["⠋", "⠙", "⠹", "⠸"];

    /// Arrow animation
    pub const ARROWS: &[&str] &["▹", "▸", "▹", "▸"];

    /// Pulse animation
    pub const PULSE: &[&str] &["◐", "◑", "◒", "◓", "◔", "◕", "◖", "◗", "◘", "○"];

    /// Thinking animation
    pub const THINKING: &[&str] &["🤔", "🧠", "💭", "💬"];

    /// Writing animation
    pub const WRITING: &[&str] &["✍", "✍", "✍"];

    /// Download animation
    pub const DOWNLOAD: &[&str] &["⏳", "⏳", "⏳"];
}

/// Decorative elements
pub mod decorative {
    /// Stars and sparkles
    pub const STARS: &str = "✨⭐🌟💫⭐";

    /// Sparkles
    pub const SPARKLES: &str = "✨✨✨";

    /// Hearts
    pub const HEARTS: &str = "❤️💕💖💝💗";

    /// Fire
    pub const FIRE: &str = "🔥💥⚡";

    /// Crystal
    pub const CRYSTAL: &str = "💎💎💎";

    /// Rainbow
    pub const RAINBOW: &str = "🌈🌈";

    /// Lightning
    pub const LIGHTNING: &str = "⚡⚡";

    /// Robot faces
    pub const ROBOT_FACES: &[&str] &["🤖️", "🤖", "🤖", "🤖️"];

    /// Computer
    pub const COMPUTER: &[&str] &["💻", "💻", "💻"];

    /// Database
    pub const DATABASE: &[&str] &["🗄️", "🗄", "🗄️"];

    /// Document
    pub const DOCUMENT: &[&str] &["📄", "📄", "📄"];

    /// Chart/graph
    pub const CHART: &[&str] &["📊", "📈", "📉"];

    /// Lock/secure
    pub const LOCK: &[&str] &["🔒", "🔐", "🔐"];

    /// Key/credential
    pub const KEY: &[&str] &["🔑", "🔐", "🔑"];

    /// Cloud/storage
    pub const CLOUD: &[&str] &["☁️", "☁", "☁️"];

    /// Network/connectivity
    pub const NETWORK: &[&str] &["🌐", "🌐", "🌐"];

    /// Shield/security
    pub const SHIELD: &[&str] &["🛡️", "🛡", "🛡️"];
}

/// Status indicators
pub mod status {
    /// Success states
    pub const SUCCESS: &[&str] &["✅", "✓", "👍", "🎉"];

    /// Error states
    pub const ERROR: &[&str] &["❌", "✗", "⚠️", "🚫"];

    /// Loading states
    pub const LOADING: &[&str] &["⏳", "🔄", "⏸"];

    /// Info states
    pub const INFO: &[&str] &["ℹ️", "ℹ", "💡"];

    /// Warning states
    pub const WARNING: &[&str] &["⚠️", "⚠", "🔔"];

    /// Question states
    pub const QUESTION: &[&str] &["❓", "❔", "❓"];
}

/// Chat role icons
pub mod chat {
    pub const USER: &str = "👤";
    pub const ASSISTANT: &str = "🤖";
    pub const SYSTEM: &str = "⚙️";
    pub const THINKING: &str = "🤔";
    pub const SPEAKING: &str = "💬";
    pub const LISTENING: &str = "👂";
}

/// Feature icons
pub mod features {
    pub const CHAT: &str = "💬";
    pub const RAG: &str = "📚";
    pub const IMAGE: &str = "🖼️";
    pub const PDF: &str = "📄";
    pub const CONFIG: &str = "⚙️";
    pub const SESSION: &str = "💾";
    pub const MEMORY: &str = "🧠";
    pub const DEBUG: &str = "🐛";
    pub const HELP: &str = "❓";
    pub const EXIT: &str = "🚪";
    pub const SAVE: &str = "💾";
    pub const LOAD: &str = "📥";
    pub const DELETE: &str = "🗑️";
    pub const COPY: &str = "📋";
    pub const PASTE: &str = "📋";
    pub const EDIT: &str = "✏️";
    pub const SEARCH: &str = "🔍";
    pub const FILTER: &str = "🔽";
    pub const SORT: &str = "🔤";
    pub const UPLOAD: &str = "📤";
    pub const DOWNLOAD: &str = "📥";
}

/// Activity indicators
pub mod activity {
    pub const WORKING: &str = "🔨";
    pub const PROCESSING: &str = "⚙️";
    pub const THINKING: &str = "🤔";
    pub const LOADING: &str = "🔄";
    pub const CONNECTING: &str = "🔗";
    pub const DOWNLOADING: &str = "📥";
    pub const UPLOADING: &str = "📤";
    pub const CALCULATING: &str = "🧮";
    pub const GENERATING: &str = "🎨";
    pub const RENDERING: &str = "🖼️";
    pub const COMPILING: &str = "⚙️";
}

/// Random decorative elements
pub mod random {
    /// Get a random sparkle
    pub fn sparkle() -> &'static str {
        use std::collections::Lazy;
        static SPARKLES: Lazy<Vec<&'static str>> = Lazy::new(|| {
            vec!["✨", "⭐", "🌟", "💫", "⚡"]
        });

        use std::collections::slice::SliceRandom;
        SPARKLES.choose(&mut rand::thread_rng()).unwrap()
    }

    /// Get a random success emoji
    pub fn success() -> &'static str {
        use std::collections::Lazy;
        static SUCCESS_EMOJIS: Lazy<Vec<&'static str>> = Lazy::new(|| {
            vec!["✅", "✓", "👍", "🎉", "🎊"]
        });

        use std::collections::slice::SliceRandom;
        SUCCESS_EMOJIS.choose(&mut rand::thread_rng()).unwrap()
    }

    /// Get a random error emoji
    pub fn error() -> &'static str {
        use std::collections::Lazy;
        static ERROR_EMOJIS: Lazy<Vec<&'static str>> = Lazy::new(|| {
            vec!["❌", "✗", "⚠️", "🚫", "💥"]
        });

        use std::collections::slice::SliceRandom;
        ERROR_EMOJIS.choose(&mut rand::thread_rng()).unwrap()
    }
}