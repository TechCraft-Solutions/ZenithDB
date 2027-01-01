// forge-thin-shell: the app is JSON; the library boots it.
fn main() {
  forge::platform::set_launcher_icon(include_bytes!("../packaging/zenithdb.png"));
  forge::start("com.tcs.zenithdb").expect("forge app failed");
}
