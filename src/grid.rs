//! 网格计算：在 [lower, upper] 区间内生成等差价位。

#[derive(Debug, Clone)]
pub struct GridConfig {
    pub symbol: String,
    pub lower: f64,
    pub upper: f64,
    pub grids: u32,
    /// 每格下单数量（基础币种）
    pub order_size: f64,
}

impl GridConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.lower <= 0.0 || self.upper <= self.lower {
            return Err("需满足 0 < lower < upper".into());
        }
        if self.grids < 2 {
            return Err("grids 至少为 2".into());
        }
        if self.order_size <= 0.0 {
            return Err("order_size 必须大于 0".into());
        }
        Ok(())
    }

    /// 返回 grids + 1 个等差价位（从低到高）。
    pub fn levels(&self) -> Vec<f64> {
        let step = (self.upper - self.lower) / self.grids as f64;
        (0..=self.grids).map(|i| self.lower + step * i as f64).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> GridConfig {
        GridConfig { symbol: "BTCUSDT".into(), lower: 100.0, upper: 200.0, grids: 4, order_size: 0.01 }
    }

    #[test]
    fn levels_are_evenly_spaced() {
        assert_eq!(cfg().levels(), vec![100.0, 125.0, 150.0, 175.0, 200.0]);
    }

    #[test]
    fn validate_rejects_bad_range() {
        let mut c = cfg();
        c.upper = 50.0;
        assert!(c.validate().is_err());
    }
}
