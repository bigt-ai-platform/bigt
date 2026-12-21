//! Standalone layout-only companion for running older Bigt daemons.

#[cfg(target_os = "linux")]
#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    use bigt_base::mobile_sync::niri;
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => niri::run().await,
        [option] if option == "--check" || option == "--verify" => {
            let summary = niri::summary(option == "--verify").await.map_err(|_| {
                anyhow::anyhow!("check niri, mobile sync status and Bigt account login")
            })?;
            println!("{summary}");
        }
        _ => anyhow::bail!("usage: bigt-niri-layout [--check | --verify]"),
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("bigt-niri-layout requires Linux and niri");
}
