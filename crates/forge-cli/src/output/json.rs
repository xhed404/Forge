pub fn string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}
