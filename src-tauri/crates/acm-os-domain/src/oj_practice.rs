#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Platform {
    Codeforces,
    AtCoder,
    Luogu,
}

impl Platform {
    pub const ALL: [Self; 3] = [Self::Codeforces, Self::AtCoder, Self::Luogu];

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|platform| platform.code() == value)
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Codeforces => "codeforces",
            Self::AtCoder => "atcoder",
            Self::Luogu => "luogu",
        }
    }

    pub fn handle(self, value: &str) -> Option<String> {
        let value = value.trim();
        match self {
            Self::Luogu => value
                .parse::<u64>()
                .ok()
                .filter(|uid| *uid > 0 && value.bytes().all(|byte| byte.is_ascii_digit()))
                .map(|uid| uid.to_string()),
            Self::Codeforces | Self::AtCoder => {
                let allowed = |byte: u8| {
                    byte.is_ascii_alphanumeric()
                        || byte == b'_'
                        || (self == Self::Codeforces && matches!(byte, b'-' | b'.'))
                };
                ((1..=32).contains(&value.len())
                    && value.bytes().all(allowed)
                    && !matches!(value, "." | ".."))
                .then(|| value.to_owned())
            }
        }
    }
}
