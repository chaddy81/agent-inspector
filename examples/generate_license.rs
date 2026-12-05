use agent_inspector::license::generate_license;

fn main() {
    let key = generate_license();
    println!("{}", key);
}