pub mod namehelpers {
    pub fn get_full_name(first: &str, last: &str) -> String {
        format!("{0} {1}", first, last)
    }
}