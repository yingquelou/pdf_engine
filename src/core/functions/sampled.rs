//! Type 0 采样函数（ISO 32000-1 §7.10.2，Table 40）。
//!
//! 样本存于流中按 `/BitsPerSample`（1/2/4/8/12/16/24/32）逐位 MSB-first
//! 打包，维度主序展开（第一维变化最慢），每点连续放 n 个输出值。
//! 求值：输入经 /Encode 归一到各维网格下标，做**多线性插值**；
//! `/Order 3` 且所有维 `/Size >= 4` 时改做**三次样条（Catmull-Rom）插值**
//! （规范：某维 `Size < 4` 时三次插值不可能，该维退回线性），输出经
//! `/Decode` 映射并截断到 `/Range`。

use super::{FunctionError, Result, err, parse_numbers};
use crate::core::types::Dict;

/// Type 0 采样函数。
#[derive(Debug, Clone, PartialEq)]
pub struct SampledFunction {
    /// 定义域。
    pub(crate) domain: Vec<(f64, f64)>,
    /// 值域（Type 0 必填）。
    pub(crate) range: Vec<(f64, f64)>,
    /// 各维网格点数（/Size）。
    size: Vec<usize>,
    /// 每样本位数（/BitsPerSample）。
    #[allow(dead_code)]
    bits_per_sample: u32,
    /// 插值阶数（/Order：1 线性或 3 三次样条）。
    order: u8,
    /// /Encode（默认 [0 size-1] 每维）。
    encode: Vec<(f64, f64)>,
    /// 已解码为实数的样本表：`维度主序` 展开，每点 n_out 个值。
    samples: Vec<f64>,
}

impl SampledFunction {
    pub(super) fn from_dict(dict: &Dict, stream: Option<&[u8]>) -> Result<Self> {
        let domain = super::parse_ordered_pairs(dict, "Domain")?;
        let range = super::parse_ordered_pairs(dict, "Range")?;
        let m = domain.len();
        let n_out = range.len();

        // /Size：m 个正整数
        let size = dict
            .get("Size")
            .ok_or_else(|| FunctionError("missing required key /Size".into()))
            .and_then(|v| parse_numbers(v, "Size"))?;
        if size.len() != m {
            return err(format!("/Size must have {m} value(s), got {}", size.len()));
        }
        let size: Vec<usize> = size
            .iter()
            .map(|&s| {
                if s < 1.0 || s.fract() != 0.0 {
                    return Err(FunctionError(format!(
                        "/Size values must be positive integers, got {s}"
                    )));
                }
                Ok(s as usize)
            })
            .collect::<Result<_>>()?;

        // /BitsPerSample ∈ {1, 2, 4, 8, 12, 16, 24, 32}
        let bits_raw = super::required_number(dict, "BitsPerSample")?;
        if !matches!(bits_raw as i64, 1 | 2 | 4 | 8 | 12 | 16 | 24 | 32) || bits_raw.fract() != 0.0
        {
            return err(format!(
                "/BitsPerSample must be one of 1/2/4/8/12/16/24/32, got {bits_raw}"
            ));
        }
        let bits = bits_raw as u32;

        // /Order：1 线性（默认）或 3 三次样条
        // （Table 39，§7.10.2：有效值仅 1 与 3，缺省 1）。
        let order = match dict.get("Order") {
            None | Some(crate::core::types::Value::Null) => 1,
            Some(v) => {
                let value = v
                    .as_integer()
                    .ok_or_else(|| FunctionError(format!("invalid /Order: {}", v.type_name())))?;
                if value != 1 && value != 3 {
                    return err(format!(
                        "sampled function /Order {value} is invalid (expected 1 or 3)"
                    ));
                }
                value as u8
            }
        };

        // /Encode：默认 [0, size_j - 1] 每维
        let encode = match dict.get("Encode") {
            None | Some(crate::core::types::Value::Null) => {
                size.iter().map(|&s| (0.0, (s - 1) as f64)).collect()
            }
            Some(_) => {
                let e = super::parse_pairs(dict, "Encode")?;
                if e.len() != m {
                    return err(format!("/Encode must have {m} pair(s), got {}", e.len()));
                }
                e
            }
        };

        // /Samples：流数据，按位解包后经 /Decode 映射为实数
        let data = stream
            .ok_or_else(|| FunctionError("type 0 function requires /Samples stream data".into()))?;
        let total_points: usize = size.iter().product();
        let total_values = total_points
            .checked_mul(n_out)
            .ok_or_else(|| FunctionError("sample count overflow".into()))?;
        let raw = read_bits(data, bits, total_values)?;
        let max_code = ((1u64 << bits) - 1) as f64;
        let decode = match dict.get("Decode") {
            None | Some(crate::core::types::Value::Null) => range.clone(),
            Some(_) => {
                // /Decode 允许 lo > hi 的反向映射，保持原顺序
                let d = super::parse_pairs(dict, "Decode")?;
                if d.len() != n_out {
                    return err(format!(
                        "/Decode must have {n_out} pair(s), got {}",
                        d.len()
                    ));
                }
                d
            }
        };
        // 解包顺序：维度主序、每点 n_out 个连续值（与插值索引一致）。
        let mut samples = Vec::with_capacity(total_values);
        for &code in &raw {
            let normalized = code as f64 / max_code;
            let k = samples.len() % n_out;
            samples.push(decode[k].0 + (decode[k].1 - decode[k].0) * normalized);
        }

        Ok(Self {
            domain,
            range,
            size,
            bits_per_sample: bits,
            order,
            encode,
            samples,
        })
    }

    pub(super) fn eval(&self, input: &[f64]) -> Result<Vec<f64>> {
        let m = self.domain.len();
        let n_out = self.range.len();
        let input = super::check_input(input, m)?;

        // 归一到各维网格下标：floor + 小数部分。
        let mut idx = vec![0usize; m];
        let mut frac = vec![0.0f64; m];
        for j in 0..m {
            let x = super::clamp_to(input[j], self.domain[j]);
            let (e0, e1) = self.encode[j];
            let s_max = (self.size[j] - 1) as f64;
            let span = self.domain[j].1 - self.domain[j].0;
            let mut e = if span.abs() < f64::EPSILON {
                e0
            } else {
                e0 + (x - self.domain[j].0) / span * (e1 - e0)
            };
            if e < 0.0 {
                e = 0.0;
            } else if e > s_max {
                e = s_max;
            }
            let i = e.floor();
            if i as usize >= self.size[j] {
                idx[j] = self.size[j] - 1;
                frac[j] = 0.0;
            } else {
                idx[j] = i as usize;
                frac[j] = e - i;
            }
        }

        // 各维插值核：线性取两点，三次样条取四点；随后做张量积。
        // 规范：Order 3 时若某维 Size < 4 则该维退回线性。
        let cubic = self.order == 3 && self.size.iter().all(|&s| s >= 4);
        let mut kernels: Vec<Vec<(usize, f64)>> = Vec::with_capacity(m);
        for j in 0..m {
            let s_max = self.size[j] - 1;
            if cubic {
                // Catmull-Rom：取 i-1, i, i+1, i+2（边界 clamp 到网格内）。
                let x = frac[j];
                let x2 = x * x;
                let x3 = x2 * x;
                let weights = [
                    -0.5 * x3 + x2 - 0.5 * x,
                    1.5 * x3 - 2.5 * x2 + 1.0,
                    -1.5 * x3 + 2.0 * x2 + 0.5 * x,
                    0.5 * x3 - 0.5 * x2,
                ];
                let mut kernel = Vec::with_capacity(4);
                for (k, w) in weights.iter().enumerate() {
                    let pos = (idx[j] + k).saturating_sub(1).min(s_max);
                    if *w != 0.0 {
                        kernel.push((pos, *w));
                    }
                }
                // 权重之和应为 1；clamp 边界处合并重复网格点。
                let mut merged: Vec<(usize, f64)> = Vec::with_capacity(kernel.len());
                for (pos, w) in kernel {
                    if let Some(last) = merged.last_mut()
                        && last.0 == pos
                    {
                        last.1 += w;
                    } else {
                        merged.push((pos, w));
                    }
                }
                kernels.push(merged);
            } else {
                kernels.push(vec![(idx[j], 1.0 - frac[j]), ((idx[j] + 1).min(s_max), frac[j])]);
            }
        }

        let mut out = vec![0.0f64; n_out];
        // 张量积：对每维核项做笛卡尔积，累加加权样本。
        let mut combos: Vec<(usize, f64)> = vec![(0, 1.0)];
        for (j, kernel) in kernels.iter().enumerate() {
            let mut next = Vec::with_capacity(combos.len() * kernel.len());
            for &(flat, weight) in &combos {
                for &(pos, w) in kernel {
                    next.push((flat * self.size[j] + pos, weight * w));
                }
            }
            combos = next;
        }
        for (flat, weight) in combos {
            if weight == 0.0 {
                continue;
            }
            let base = flat * n_out;
            for (k, o) in out.iter_mut().enumerate() {
                *o += weight * self.samples[base + k];
            }
        }

        super::clip_output(&mut out, Some(&self.range));
        Ok(out)
    }
}

/// 从 MSB-first 位流读取 `count` 个 `width` 位无符号整数；数据不足报错。
fn read_bits(data: &[u8], width: u32, count: usize) -> Result<Vec<u32>> {
    let total_bits = count
        .checked_mul(width as usize)
        .ok_or_else(|| FunctionError("bit count overflow".into()))?;
    if data.len() * 8 < total_bits {
        return err(format!(
            "sample data truncated: need {total_bits} bits, got {}",
            data.len() * 8
        ));
    }
    let mut out = Vec::with_capacity(count);
    let mut bit_pos = 0usize;
    for _ in 0..count {
        let mut v = 0u32;
        for _ in 0..width {
            let byte = data[bit_pos >> 3];
            let bit = (byte >> (7 - (bit_pos & 7))) & 1;
            v = (v << 1) | bit as u32;
            bit_pos += 1;
        }
        out.push(v);
    }
    Ok(out)
}
