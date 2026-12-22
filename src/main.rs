mod grid;

use grid::GridConfig;

fn main() {
    let cfg = GridConfig {
        symbol: "BTCUSDT".into(),
        lower: 60000.0,
        upper: 70000.0,
        grids: 10,
        order_size: 0.001,
    };
    if let Err(e) = cfg.validate() {
        eprintln!("配置错误: {e}");
        std::process::exit(1);
    }
    println!("{} 网格价位:", cfg.symbol);
    for p in cfg.levels() {
        println!("  {p:.2}");
    }
}
