//! How a command is written so that the shell it is pasted into takes every word as it is.

#[cfg(test)]
mod tests;

/// A kind of shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Shell {
    /// Those of macOS and Linux, which go on after a line that ends with a backslash.
    Posix,
    /// PowerShell and the command prompt of Windows. They have no sign in common for a line
    /// that goes on, and double quotes are the only ones that both know.
    Windows,
}

impl Shell {
    /// The one of this computer.
    pub(super) const HERE: Self = if cfg!(windows) {
        Self::Windows
    } else {
        Self::Posix
    };

    /// The command of these `words`.
    pub(super) fn line(self, words: &[String]) -> String {
        let words: Vec<String> = words.iter().map(|word| self.quoted(word)).collect();
        words.join(match self {
            Self::Posix => " \\\n  ",
            Self::Windows => " ",
        })
    }

    /// `word` as it takes it for one.
    fn quoted(self, word: &str) -> String {
        // PowerShell makes a list of what has a comma in it.
        let harmless = match self {
            Self::Posix => "/._-+=:,@",
            Self::Windows => r"\/._-+=:",
        };
        let plain = |letter: char| letter.is_ascii_alphanumeric() || harmless.contains(letter);
        if word.chars().all(plain) {
            return word.to_owned();
        }
        match self {
            Self::Posix => format!("'{}'", word.replace('\'', r"'\''")),
            // No name of a file has a double quote in it there.
            Self::Windows => format!("\"{word}\""),
        }
    }
}
